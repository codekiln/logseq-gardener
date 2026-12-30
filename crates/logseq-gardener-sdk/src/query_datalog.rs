//! The Datalog subset an advanced query's `:query` may use, read and run over the pages and
//! blocks of a garden:
//!
//! ```clojure
//! [:find (pull ?h [*])
//!  :in $ ?start ?today
//!  :where [?h :block/marker ?marker]
//!         [(contains? #{"NOW" "DOING"} ?marker)]
//!         [?h :block/page ?p]
//!         [?p :block/journal? true]
//!         [?p :block/journal-day ?d]
//!         [(>= ?d ?start)]
//!         [(<= ?d ?today)]]
//! ```
//!
//! A clause is a data pattern `[?e :attribute]` or `[?e :attribute v]`, where `v` is a
//! variable, a literal or `_`; a binding clause `[(get ?m :key) ?out]`; or a predicate
//! clause such as `[(contains? a b)]`, `[(= a b)]` or `[(< a b)]`. Variables bind in order,
//! as in Datascript, so a function that reads an unbound variable is an error when the
//! query is read.
//!
//! The query runs as Datascript does, over a set of bindings that each clause extends or
//! narrows. An entity is a number, its `:db/id`, so `[?b :block/page ?p]` binds `?p` to the
//! page's number and `[?p :block/journal? true]` reads that page. Each variable that names
//! an entity is a page or a block, from the attributes its patterns use.
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::Arc;

use crate::journals::JournalDate;
use crate::page_names::namespace_parent;
use crate::query::{QueryError, QueryErrorKind};
use crate::query_clock::{LocalClock, TimeOfDay};
use crate::query_form::{Form, FormKind};
use crate::query_page::{PageRecord, Row, page_tag_names, typed_properties};
use crate::query_script::{Builtin, Meter, Thrown, Value, call_builtin, compare, equal, get};

/// An attribute a data pattern may match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attribute {
    Name,
    OriginalName,
    Properties,
    Journal,
    JournalDay,
    Marker,
    Priority,
    Content,
    Page,
    Refs,
    PathRefs,
    Scheduled,
    Deadline,
    Tags,
    Namespace,
    Parent,
    CreatedAt,
    UpdatedAt,
}

/// What an entity variable names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A plain value, or a variable no pattern uses as an entity.
    Value,
    Page,
    Block,
    /// Either a page or a block: a variable used as both, or one that only `:block/parent`
    /// names. A scan for it reads pages and blocks.
    Conflict,
}

impl Attribute {
    fn read(name: &str) -> Option<Self> {
        Some(match name {
            "block/name" => Self::Name,
            "block/original-name" => Self::OriginalName,
            "block/properties" => Self::Properties,
            "block/journal?" => Self::Journal,
            "block/journal-day" => Self::JournalDay,
            "block/marker" => Self::Marker,
            "block/priority" => Self::Priority,
            "block/content" => Self::Content,
            "block/page" => Self::Page,
            "block/refs" => Self::Refs,
            "block/path-refs" => Self::PathRefs,
            "block/scheduled" => Self::Scheduled,
            "block/deadline" => Self::Deadline,
            "block/tags" => Self::Tags,
            "block/namespace" => Self::Namespace,
            "block/parent" => Self::Parent,
            "block/created-at" => Self::CreatedAt,
            "block/updated-at" => Self::UpdatedAt,
            _ => return None,
        })
    }

    /// The kind of entity that has the attribute; `None` for one both kinds have. In a
    /// Markdown graph only a page has `:block/tags`: Logseq 0.10.15 fills it from the page's
    /// `tags::` property, and a block's tags come only from an Org heading.
    fn subject(self) -> Option<Kind> {
        match self {
            Self::Name
            | Self::OriginalName
            | Self::Journal
            | Self::JournalDay
            | Self::Tags
            | Self::Namespace => Some(Kind::Page),
            Self::Properties => None,
            _ => Some(Kind::Block),
        }
    }

    /// Whether the attribute's value is a page.
    fn names_page(self) -> bool {
        matches!(
            self,
            Self::Page | Self::Refs | Self::PathRefs | Self::Tags | Self::Namespace
        )
    }

    /// Whether the attribute's value is an entity: a page, or for `:block/parent` a page or
    /// a block.
    fn names_entity(self) -> bool {
        self.names_page() || self == Self::Parent
    }
}

/// A Datascript aggregate a `:find` may call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Aggregate {
    Count,
    CountDistinct,
    Sum,
    Avg,
    Min,
    Max,
}

impl Aggregate {
    fn read(name: &str) -> Option<Self> {
        Some(match name {
            "count" => Self::Count,
            "count-distinct" => Self::CountDistinct,
            "sum" => Self::Sum,
            "avg" => Self::Avg,
            "min" => Self::Min,
            "max" => Self::Max,
            _ => return None,
        })
    }

    /// The aggregate of a group's values, as Datascript 1.5.3 computes it.
    fn apply(self, values: &[Value], meter: &mut Meter) -> Result<Value, Thrown> {
        meter.charge(values.len() as u64)?;
        let numbers = || {
            values
                .iter()
                .map(|value| match value {
                    Value::Num(n) => Ok(*n),
                    other => Err(Thrown::Error(format!("{} is not a number", other.pr_str()))),
                })
                .collect::<Result<Vec<f64>, Thrown>>()
        };
        Ok(match self {
            Self::Count => Value::Num(values.len() as f64),
            Self::CountDistinct => {
                let distinct: BTreeSet<String> = values.iter().map(Value::pr_str).collect();
                Value::Num(distinct.len() as f64)
            }
            Self::Sum => Value::Num(numbers()?.iter().sum()),
            Self::Avg => {
                let numbers = numbers()?;
                Value::Num(numbers.iter().sum::<f64>() / numbers.len() as f64)
            }
            Self::Min | Self::Max => {
                let mut best = values[0].clone();
                for value in &values[1..] {
                    let order = compare(value, &best)?;
                    if (self == Self::Min && order < 0.0) || (self == Self::Max && order > 0.0) {
                        best = value.clone();
                    }
                }
                best
            }
        })
    }
}

/// One element of a `:find` that finds values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FindElement {
    Var(usize),
    Aggregate(Aggregate, usize),
}

impl FindElement {
    fn slot(self) -> usize {
        match self {
            Self::Var(slot) | Self::Aggregate(_, slot) => slot,
        }
    }
}

/// What a `:find` returns.
#[derive(Clone, Debug, PartialEq)]
enum Find {
    /// `(pull ?x [*])`, by the slot it pulls.
    Pull(usize),
    /// Variables and aggregates.
    Values(Vec<FindElement>),
}

/// What a query found: the pages and blocks a pull names, or the values of a `:find` of
/// variables and aggregates, each tuple's values one after another, as Logseq flattens them.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Found(Vec<Found>),
    Values(Vec<Value>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Operand {
    /// A variable, by its slot.
    Var(usize),
    Lit(Value),
}

#[derive(Clone, Debug, PartialEq)]
enum Target {
    /// No third place, or `_`.
    Any,
    Var(usize),
    Lit(Value),
}

/// A `clojure.string` test a clause may call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TextTest {
    Includes,
    StartsWith,
    EndsWith,
}

#[derive(Clone, Debug, PartialEq)]
enum Clause {
    Data {
        subject: usize,
        attribute: Attribute,
        target: Target,
    },
    /// `[(get a b) ?out]`, with an optional default as the third argument, or
    /// `[(str a) ?out]`.
    Bind(Builtin, Vec<Operand>, usize),
    /// `[(contains? a b)]`, `[(= a b)]`, `[(< a b)]`, `[(get m k)]` and the like.
    Predicate(Builtin, Vec<Operand>),
    /// `[(clojure.string/includes? a b)]` and the like.
    Text(TextTest, Vec<Operand>),
    /// `[(missing? $ ?e :attribute)]`.
    Missing(usize, Attribute),
    /// `(or …)`, `(or-join …)` and a rule call: each branch is a conjunction.
    Or(Vec<Vec<Clause>>),
    /// `(not …)` and `(not-join …)`. `origin` is a slot of the engine's own that numbers
    /// each binding while the clauses inside run.
    Not { clauses: Vec<Clause>, origin: usize },
}

/// A rule: its name, its head's variables and its body.
#[derive(Clone, Debug)]
struct Rule {
    name: String,
    params: Vec<String>,
    body: Vec<Form>,
    /// A rule of Logseq's own, whose offsets point into [`BUILT_IN_RULES`], not the query.
    built_in: bool,
}

/// Logseq 0.10.15's query rules, which Logseq adds to a query whose `:where` names one
/// (<https://github.com/logseq/logseq/blob/0.10.15/deps/db/src/logseq/db/rules.cljc#L68-L159>,
/// <https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_custom.cljs#L25-L57>).
const BUILT_IN_RULES: &str = r#"[
[(page-property ?p ?key ?val)
 [?p :block/name]
 [?p :block/properties ?prop]
 [(get ?prop ?key) ?v]
 (or [(= ?v ?val)] [(contains? ?v ?val)])]
[(has-page-property ?p ?key)
 [?p :block/name]
 [?p :block/properties ?prop]
 [(get ?prop ?key)]]
[(task ?b ?markers)
 [?b :block/marker ?marker]
 [(contains? ?markers ?marker)]]
[(priority ?b ?priorities)
 [?b :block/priority ?priority]
 [(contains? ?priorities ?priority)]]
[(page-tags ?p ?tags)
 [?p :block/tags ?t]
 [?t :block/name ?tag]
 [(contains? ?tags ?tag)]]
[(all-page-tags ?p)
 [_ :block/tags ?p]]
[(between ?b ?start ?end)
 [?b :block/page ?p]
 [?p :block/journal? true]
 [?p :block/journal-day ?d]
 [(>= ?d ?start)]
 [(<= ?d ?end)]]
[(has-property ?b ?prop)
 [?b :block/properties ?bp]
 [(missing? $ ?b :block/name)]
 [(get ?bp ?prop)]]
[(block-content ?b ?query)
 [?b :block/content ?content]
 [(clojure.string/includes? ?content ?query)]]
[(page ?b ?page-name)
 [?b :block/page ?bp]
 [?bp :block/name ?page-name]]
[(namespace ?p ?namespace)
 [?p :block/namespace ?parent]
 [?parent :block/name ?namespace]]
[(property ?b ?key ?val)
 [?b :block/properties ?prop]
 [(missing? $ ?b :block/name)]
 [(get ?prop ?key) ?v]
 [(str ?val) ?str-val]
 (or [(= ?v ?val)]
     [(contains? ?v ?val)]
     [(contains? ?v ?str-val)])]
[(page-ref ?b ?page-name)
 [?b :block/path-refs ?br]
 [?br :block/name ?page-name]]
]"#;

/// A query in the subset, ready to run.
#[derive(Clone, Debug, PartialEq)]
pub struct DatalogQuery {
    clauses: Vec<Clause>,
    variables: Vec<String>,
    kinds: Vec<Kind>,
    find: Find,
    /// The slots `:in $ ?a …` names, in order.
    inputs: Vec<usize>,
    /// The position in `:inputs` of the value `%` names, when `:inputs` holds it.
    rules_input: Option<usize>,
    /// The first block attribute a pattern reads, as written.
    block_attribute: Option<String>,
}

/// A page or block a query found: a page by its position in the source, a block by its
/// position in the source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Found {
    Page(usize),
    Block(usize),
}

/// The pages and blocks a query runs over. Pages come in the order a page result keeps,
/// and blocks in the order a block result keeps. A source with no blocks keeps the default
/// block methods.
pub trait DatalogSource {
    fn page_count(&self) -> usize;
    /// A page as a transform sees it.
    fn page_row(&self, page: usize) -> Rc<Row>;
    /// A journal's date; `None` for any other page.
    fn journal_day(&self, page: usize) -> Option<JournalDate>;
    fn block_count(&self) -> usize {
        0
    }
    fn block_page(&self, _block: usize) -> usize {
        unreachable!("a source with blocks says which page holds each")
    }
    fn block_parent(&self, _block: usize) -> Option<usize> {
        None
    }
    fn block_marker(&self, _block: usize) -> Option<&str> {
        None
    }
    fn block_priority(&self, _block: usize) -> Option<&str> {
        None
    }
    fn block_content(&self, _block: usize) -> String {
        String::new()
    }
    /// The pages the block names, with their namespace parents.
    fn block_refs(&self, _block: usize) -> Vec<usize> {
        Vec::new()
    }
    /// The pages the block, its ancestors and its page name, and the block's page.
    fn block_path_refs(&self, _block: usize) -> Vec<usize> {
        Vec::new()
    }
    /// The block's properties, keys lower case, in source order.
    fn block_properties(&self, _block: usize) -> Vec<(String, String)> {
        Vec::new()
    }
    /// The date written in the block's last `SCHEDULED: <…>`.
    fn block_scheduled(&self, _block: usize) -> Option<JournalDate> {
        None
    }
    /// The date written in the block's last `DEADLINE: <…>`.
    fn block_deadline(&self, _block: usize) -> Option<JournalDate> {
        None
    }
    /// The pages the page's `tags::` property names.
    fn page_tags(&self, page: usize) -> Vec<usize>;
    /// The page whose name is the page's name up to its last `/`.
    fn page_namespace(&self, page: usize) -> Option<usize>;
}

/// Each page's `:block/tags` and `:block/namespace`, found by lower-case page name among
/// the pages a query runs over, as Logseq 0.10.15 links them: a page's tags are the pages
/// its `tags::` property names
/// (<https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/extract.cljc#L96-L102>),
/// and its namespace is the page named by its name up to the last `/`
/// (<https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L287-L318>).
/// A name no page has links nothing.
#[derive(Clone, Debug, Default)]
pub struct PageLinks {
    tags: Vec<Vec<usize>>,
    namespaces: Vec<Option<usize>>,
}

/// The namespace parent Logseq 0.10.15 gives a page name: the name up to its last `/`,
/// after slashes at its ends are removed, and none for a URL, a name that starts `./` or
/// `../`, or a name that holds a `[[` (`page-name->map` and `namespace-page?`,
/// <https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L301-L318>,
/// <https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/text.cljs#L79-L85>).
pub fn logseq_namespace_parent(name: &str) -> Option<&str> {
    let name = name.trim_matches('/');
    if name.contains("[[")
        || name.starts_with("./")
        || name.starts_with("../")
        || name.contains("://")
    {
        return None;
    }
    namespace_parent(name).filter(|parent| !parent.trim().is_empty())
}

impl PageLinks {
    pub fn new(rows: &[Rc<Row>]) -> Self {
        Self::with_fallback(rows, |_| None)
    }

    /// [`Self::new`], with `fallback` finding the page for a name no page's lower-case name
    /// matches, such as a journal written in another date format.
    pub fn with_fallback(rows: &[Rc<Row>], fallback: impl Fn(&str) -> Option<usize>) -> Self {
        let by_name: HashMap<&str, usize> = rows
            .iter()
            .enumerate()
            .map(|(position, row)| (&*row.name, position))
            .collect();
        let find = |name: &str| {
            by_name
                .get(name.trim().to_lowercase().as_str())
                .copied()
                .or_else(|| fallback(name))
        };
        let tags = rows
            .iter()
            .map(|row| {
                let mut pages: Vec<usize> = Vec::new();
                for name in row.tag_names() {
                    if let Some(page) = find(&name)
                        && !pages.contains(&page)
                    {
                        pages.push(page);
                    }
                }
                pages
            })
            .collect();
        let namespaces = rows
            .iter()
            .map(|row| logseq_namespace_parent(&row.original_name).and_then(find))
            .collect();
        Self { tags, namespaces }
    }

    pub fn tags(&self, page: usize) -> Vec<usize> {
        self.tags.get(page).cloned().unwrap_or_default()
    }

    pub fn namespace(&self, page: usize) -> Option<usize> {
        self.namespaces.get(page).copied().flatten()
    }
}

/// The page names `:block/tags` and `:block/namespace` need that `names` lacks, as written:
/// the tags and namespace parents of each page, and the parents of those, as Logseq creates
/// a page for each. Lower-case names compare.
pub fn linked_page_names(records: &[&PageRecord]) -> Vec<String> {
    let mut known: std::collections::HashSet<String> = records
        .iter()
        .map(|record| record.original_name.to_lowercase())
        .collect();
    let mut missing = Vec::new();
    let mut add = |name: &str, missing: &mut Vec<String>| {
        let mut name = name.trim();
        loop {
            if name.is_empty() || !known.insert(name.to_lowercase()) {
                return;
            }
            missing.push(name.to_owned());
            match logseq_namespace_parent(name) {
                Some(parent) => name = parent.trim(),
                None => return,
            }
        }
    };
    for record in records {
        for tag in page_tag_names(&record.properties) {
            add(&tag, &mut missing);
        }
        if let Some(parent) = logseq_namespace_parent(&record.original_name) {
            add(parent, &mut missing);
        }
    }
    missing
}

fn unsupported(name: String, offset: usize) -> QueryError {
    QueryError {
        kind: QueryErrorKind::Unsupported(name),
        offset,
    }
}

fn syntax(message: impl Into<String>, offset: usize) -> QueryError {
    QueryError {
        kind: QueryErrorKind::Syntax(message.into()),
        offset,
    }
}

fn is_variable(form: &Form) -> Option<&str> {
    match &form.kind {
        FormKind::Symbol(name) if name.starts_with('?') && name.len() > 1 => Some(name),
        _ => None,
    }
}

fn is_wildcard(form: &Form) -> bool {
    matches!(&form.kind, FormKind::Symbol(name) if name == "_")
}

/// A literal as a value: a scalar, or a set or vector of literals.
fn literal(form: &Form) -> Result<Value, QueryError> {
    Ok(match &form.kind {
        FormKind::Nil => Value::Nil,
        FormKind::Bool(b) => Value::Bool(*b),
        FormKind::Num(n) => Value::Num(*n),
        FormKind::Str(s) => Value::str(s),
        FormKind::Keyword(k) => Value::keyword(k),
        FormKind::Set(items) => {
            let mut members: Vec<Value> = Vec::new();
            for item in items {
                let value = literal(item)?;
                if !members.iter().any(|member| equal(member, &value)) {
                    members.push(value);
                }
            }
            Value::Set(Rc::new(members))
        }
        FormKind::Vector(items) => {
            Value::vector(items.iter().map(literal).collect::<Result<_, _>>()?)
        }
        _ => return Err(unsupported(form.name(), form.offset)),
    })
}

struct Reading {
    variables: Vec<String>,
    /// Whether a clause read so far binds each slot.
    bound: Vec<bool>,
    /// The rules the query may call.
    rules: Vec<Rule>,
    /// The rules being expanded, innermost last, to find a rule that calls itself.
    expanding: Vec<String>,
    /// How many names the engine has made, to make each new one different.
    made: usize,
}

impl Reading {
    fn slot(&self, name: &str) -> Option<usize> {
        self.variables.iter().position(|v| v == name)
    }

    /// The slot of `name`, made when the name is new.
    fn slot_or_new(&mut self, name: &str) -> usize {
        self.slot(name).unwrap_or_else(|| {
            self.variables.push(name.to_owned());
            self.bound.push(false);
            self.variables.len() - 1
        })
    }

    fn is_bound(&self, name: &str) -> bool {
        self.slot(name).is_some_and(|slot| self.bound[slot])
    }

    /// A name no query can write, from `base`: a symbol the reader reads never holds a
    /// space.
    fn made_name(&mut self, base: &str) -> String {
        self.made += 1;
        format!("{base} {}", self.made)
    }

    /// Which slots are bound, as long as the slot list is now.
    fn bound_now(&self, before: &[bool]) -> Vec<bool> {
        let mut bound = before.to_vec();
        bound.resize(self.variables.len(), false);
        bound
    }

    fn operand(&self, form: &Form) -> Result<Operand, QueryError> {
        if let Some(name) = is_variable(form) {
            return match self.slot(name) {
                Some(slot) if self.bound[slot] => Ok(Operand::Var(slot)),
                _ => Err(syntax(
                    format!("unbound variable {}", written(name)),
                    form.offset,
                )),
            };
        }
        literal(form).map(Operand::Lit)
    }
}

/// A variable as the query or rule wrote it, without the number the engine adds when it
/// gives a rule's or a `not-join`'s variable a name of its own.
fn written(name: &str) -> &str {
    name.split(' ').next().unwrap_or(name)
}

/// The variables a form names, `?x` and the like.
fn variables_in(form: &Form, out: &mut BTreeSet<String>) {
    match &form.kind {
        FormKind::Symbol(_) => {
            if let Some(name) = is_variable(form) {
                out.insert(name.to_owned());
            }
        }
        FormKind::Vector(items) | FormKind::List(items) | FormKind::Set(items) => {
            for item in items {
                variables_in(item, out);
            }
        }
        FormKind::Map(pairs) => {
            for (key, value) in pairs {
                variables_in(key, out);
                variables_in(value, out);
            }
        }
        _ => {}
    }
}

/// The symbols in vectors and lists of `forms`, as Clojure's `flatten` reaches them, which
/// is how Logseq's `find-rules-in-where` finds the rules a query names
/// (<https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/datalog.cljc#L4-L13>).
fn symbols_in(forms: &[Form], out: &mut BTreeSet<String>) {
    for form in forms {
        match &form.kind {
            FormKind::Symbol(name) => {
                out.insert(name.clone());
            }
            FormKind::Vector(items) | FormKind::List(items) => symbols_in(items, out),
            _ => {}
        }
    }
}

/// `form` with each symbol `names` holds replaced by its form.
fn substitute(form: &Form, names: &HashMap<String, Form>) -> Form {
    let kind = match &form.kind {
        FormKind::Symbol(name) => match names.get(name) {
            Some(replacement) => return replacement.clone(),
            None => form.kind.clone(),
        },
        FormKind::Vector(items) => {
            FormKind::Vector(items.iter().map(|f| substitute(f, names)).collect())
        }
        FormKind::List(items) => {
            FormKind::List(items.iter().map(|f| substitute(f, names)).collect())
        }
        FormKind::Set(items) => FormKind::Set(items.iter().map(|f| substitute(f, names)).collect()),
        FormKind::Map(pairs) => FormKind::Map(
            pairs
                .iter()
                .map(|(k, v)| (substitute(k, names), substitute(v, names)))
                .collect(),
        ),
        other => other.clone(),
    };
    Form {
        offset: form.offset,
        end: form.end,
        kind,
    }
}

/// `form` with every offset moved to `at`, for a built-in rule's body, whose offsets point
/// into another text.
fn relocate(form: &Form, at: &Form) -> Form {
    let kind = match &form.kind {
        FormKind::Vector(items) => {
            FormKind::Vector(items.iter().map(|f| relocate(f, at)).collect())
        }
        FormKind::List(items) => FormKind::List(items.iter().map(|f| relocate(f, at)).collect()),
        FormKind::Set(items) => FormKind::Set(items.iter().map(|f| relocate(f, at)).collect()),
        FormKind::Map(pairs) => FormKind::Map(
            pairs
                .iter()
                .map(|(k, v)| (relocate(k, at), relocate(v, at)))
                .collect(),
        ),
        other => other.clone(),
    };
    Form {
        offset: at.offset,
        end: at.end,
        kind,
    }
}

/// `shared`, plus a name of its own, at `at`, for each variable of `body` that `shared`
/// leaves out.
fn local_names(
    body: &[Form],
    shared: &HashMap<String, Form>,
    reading: &mut Reading,
    at: (usize, usize),
) -> HashMap<String, Form> {
    let mut names = shared.clone();
    let mut locals = BTreeSet::new();
    for form in body {
        variables_in(form, &mut locals);
    }
    for local in locals {
        if let std::collections::hash_map::Entry::Vacant(entry) = names.entry(local) {
            let made = reading.made_name(entry.key());
            entry.insert(Form {
                offset: at.0,
                end: at.1,
                kind: FormKind::Symbol(made),
            });
        }
    }
    names
}

/// `body` with each variable that `shared` leaves out given a name of its own.
fn rename_locals(
    body: &[Form],
    shared: &HashMap<String, Form>,
    reading: &mut Reading,
) -> Vec<Form> {
    let names = local_names(body, shared, reading, (0, 0));
    body.iter()
        .map(|form| {
            let mut renamed = substitute(form, &names);
            keep_offsets(&mut renamed, form);
            renamed
        })
        .collect()
}

/// Copy the offsets of `original` onto `renamed`, which has the same shape.
fn keep_offsets(renamed: &mut Form, original: &Form) {
    renamed.offset = original.offset;
    renamed.end = original.end;
    match (&mut renamed.kind, &original.kind) {
        (FormKind::Vector(a), FormKind::Vector(b))
        | (FormKind::List(a), FormKind::List(b))
        | (FormKind::Set(a), FormKind::Set(b)) => {
            for (a, b) in a.iter_mut().zip(b) {
                keep_offsets(a, b);
            }
        }
        _ => {}
    }
}

/// Read a vector of rules, each `[(name ?a …) clause …]`. Datascript's `[?a]` for a
/// variable the caller must bind reads as `?a`.
fn read_rules(form: &Form, built_in: bool) -> Result<Vec<Rule>, QueryError> {
    let not_rules = || syntax("the rules are not a vector of rules", form.offset);
    let FormKind::Vector(items) = &form.kind else {
        return Err(not_rules());
    };
    let mut rules = Vec::new();
    for item in items {
        let FormKind::Vector(parts) = &item.kind else {
            return Err(not_rules());
        };
        let Some(Form {
            kind: FormKind::List(head),
            ..
        }) = parts.first()
        else {
            return Err(not_rules());
        };
        let Some(Form {
            kind: FormKind::Symbol(name),
            ..
        }) = head.first()
        else {
            return Err(not_rules());
        };
        let mut params = Vec::new();
        for param in &head[1..] {
            match (&param.kind, is_variable(param)) {
                (_, Some(name)) => params.push(name.to_owned()),
                (FormKind::Vector(items), None) => {
                    for item in items {
                        let Some(name) = is_variable(item) else {
                            return Err(unsupported(item.name(), item.offset));
                        };
                        params.push(name.to_owned());
                    }
                }
                _ => return Err(unsupported(param.name(), param.offset)),
            }
        }
        rules.push(Rule {
            name: name.clone(),
            params,
            body: parts[1..].to_vec(),
            built_in,
        });
    }
    Ok(rules)
}

/// Read a `:query` vector in the subset. An unbound variable is a syntax error; any other
/// form outside the subset is an unsupported-form error with the form's byte offset.
pub fn parse_datalog(form: &Form) -> Result<DatalogQuery, QueryError> {
    parse_datalog_with(form, None, None)
}

/// Read a `:query` vector with the map's `:rules` and `:inputs`, which give the rules the
/// query may call, as Logseq 0.10.15 gives them
/// (<https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_react.cljs#L94-L106>):
/// `:rules` joins the inputs after the `:inputs` values, `%` in `:in` names the input that
/// holds the rules, and a built-in rule's name in the `:where` adds Logseq's definition.
pub fn parse_datalog_with(
    form: &Form,
    rules: Option<&Form>,
    inputs: Option<&Form>,
) -> Result<DatalogQuery, QueryError> {
    let FormKind::Vector(items) = &form.kind else {
        return Err(unsupported(form.name(), form.offset));
    };
    let mut position = 0;
    match items.get(position).map(|f| &f.kind) {
        Some(FormKind::Keyword(k)) if k == "find" => position += 1,
        _ => {
            return Err(unsupported(
                items.first().map_or(form.name(), Form::name),
                form.offset,
            ));
        }
    }
    // `:find (pull ?x [*])`, or variables and aggregates.
    let mut reading = Reading {
        variables: Vec::new(),
        bound: Vec::new(),
        rules: Vec::new(),
        expanding: Vec::new(),
        made: 0,
    };
    let find_start = position;
    while let Some(element) = items.get(position) {
        if matches!(&element.kind, FormKind::Keyword(_)) {
            break;
        }
        position += 1;
    }
    let elements = &items[find_start..position];
    let Some(first) = elements.first() else {
        return Err(syntax(
            ":find needs (pull ?x [*]) or a variable",
            form.offset,
        ));
    };
    let pull_of = |element: &Form| match &element.kind {
        FormKind::List(parts) if matches!(parts.first().map(|f| &f.kind), Some(FormKind::Symbol(s)) if s == "pull") => {
            Some(parts.clone())
        }
        _ => None,
    };
    // Each variable `:find` names, with its offset, for the check after `:where`.
    let mut find_slots: Vec<(usize, usize)> = Vec::new();
    let find = if let Some(parts) = pull_of(first) {
        let star = parts.len() == 3
            && matches!(&parts[2].kind, FormKind::Vector(w) if w.len() == 1 && matches!(&w[0].kind, FormKind::Symbol(s) if s == "*"));
        let Some(name) = parts.get(1).and_then(is_variable).filter(|_| star) else {
            return Err(unsupported(first.name(), first.offset));
        };
        if let Some(other) = elements.get(1) {
            return Err(unsupported(other.name(), other.offset));
        }
        let slot = reading.slot_or_new(name);
        find_slots.push((slot, parts[1].offset));
        Find::Pull(slot)
    } else {
        let mut found = Vec::new();
        for element in elements {
            let found_element = match &element.kind {
                FormKind::Symbol(_) => match is_variable(element) {
                    Some(name) => {
                        let slot = reading.slot_or_new(name);
                        find_slots.push((slot, element.offset));
                        FindElement::Var(slot)
                    }
                    None => return Err(unsupported(element.name(), element.offset)),
                },
                FormKind::List(parts) => {
                    let aggregate = match parts.first().map(|f| &f.kind) {
                        Some(FormKind::Symbol(s)) => Aggregate::read(s),
                        _ => None,
                    };
                    let (Some(aggregate), [_, argument]) = (aggregate, parts.as_slice()) else {
                        let head = parts.first().unwrap_or(element);
                        return Err(unsupported(head.name(), head.offset));
                    };
                    let Some(name) = is_variable(argument) else {
                        return Err(unsupported(argument.name(), argument.offset));
                    };
                    let slot = reading.slot_or_new(name);
                    find_slots.push((slot, argument.offset));
                    FindElement::Aggregate(aggregate, slot)
                }
                _ => return Err(unsupported(element.name(), element.offset)),
            };
            found.push(found_element);
        }
        Find::Values(found)
    };
    // `:in $ ?a … %`
    let mut inputs_in = Vec::new();
    // The position of `%` among the inputs, and its offset.
    let mut percent: Option<(usize, usize)> = None;
    if matches!(items.get(position).map(|f| &f.kind), Some(FormKind::Keyword(k)) if k == "in") {
        position += 1;
        match items.get(position) {
            Some(Form {
                kind: FormKind::Symbol(s),
                ..
            }) if s == "$" => position += 1,
            Some(other) => return Err(unsupported(other.name(), other.offset)),
            None => return Err(syntax(":in names no source", form.offset)),
        }
        while let Some(input) = items.get(position) {
            if matches!(&input.kind, FormKind::Keyword(_)) {
                break;
            }
            position += 1;
            if matches!(&input.kind, FormKind::Symbol(s) if s == "%") {
                if percent.is_some() {
                    return Err(syntax(":in names % twice", input.offset));
                }
                percent = Some((inputs_in.len(), input.offset));
                continue;
            }
            let Some(name) = is_variable(input) else {
                return Err(unsupported(input.name(), input.offset));
            };
            if reading.is_bound(name) {
                return Err(syntax(format!("{name} is already bound"), input.offset));
            }
            let slot = reading.slot_or_new(name);
            reading.bound[slot] = true;
            inputs_in.push(slot);
        }
    }
    match items.get(position).map(|f| &f.kind) {
        Some(FormKind::Keyword(k)) if k == "where" => position += 1,
        Some(_) => {
            let other = &items[position];
            return Err(unsupported(other.name(), other.offset));
        }
        None => return Err(syntax(":where is missing", form.offset)),
    }
    let where_clauses = &items[position..];
    // The built-in rules the `:where` names.
    let mut named = BTreeSet::new();
    symbols_in(where_clauses, &mut named);
    let built_in: Vec<Rule> = read_rules(
        &crate::query_form::read_form(BUILT_IN_RULES, 0).expect("the built-in rules read"),
        true,
    )
    .expect("the built-in rules are rules")
    .into_iter()
    .filter(|rule| named.contains(&rule.name))
    .collect();
    let input_items: &[Form] = match inputs.map(|f| &f.kind) {
        Some(FormKind::Vector(items)) => items,
        _ => &[],
    };
    // Logseq adds its rules to the `%` input only when `%` ends `:in`; otherwise it passes
    // them as one more input, which `:in` doesn't name, and Datascript rejects the query.
    if let (Some((at, offset)), Some(rule)) = (percent, built_in.first())
        && at != inputs_in.len()
    {
        return Err(syntax(
            format!("Logseq adds its rule {} only when % ends :in", rule.name),
            offset,
        ));
    }
    let mut rules_input = None;
    match (percent, rules) {
        (Some((at, _)), _) if at < input_items.len() => {
            reading.rules = read_rules(&input_items[at], false)?;
            rules_input = Some(at);
        }
        (Some((at, _)), Some(rules)) if at == input_items.len() => {
            reading.rules = read_rules(rules, false)?;
        }
        (Some((_, offset)), _) if built_in.is_empty() => {
            return Err(syntax("% names no input that holds rules", offset));
        }
        (None, Some(rules)) if built_in.is_empty() => {
            return Err(syntax(":in names no % for the map's :rules", rules.offset));
        }
        (None, Some(rules)) => reading.rules = read_rules(rules, false)?,
        _ => {}
    }
    reading.rules.extend(built_in);
    let mut clauses = Vec::new();
    let mut block_attribute = None;
    for clause in where_clauses {
        if let FormKind::List(parts) = &clause.kind
            && matches!(parts.first().map(|f| &f.kind), Some(FormKind::Symbol(s)) if s == "and")
        {
            return Err(unsupported("and".into(), parts[0].offset));
        }
        clauses.push(parse_clause(clause, &mut reading, &mut block_attribute)?);
    }
    let kinds = infer_kinds(&clauses, reading.variables.len());
    for &(slot, offset) in &find_slots {
        let unbound = match find {
            Find::Pull(_) => kinds[slot] == Kind::Value,
            Find::Values(_) => !reading.bound[slot],
        };
        if unbound {
            let name = written(&reading.variables[slot]).to_owned();
            return Err(syntax(
                match find {
                    Find::Pull(_) => format!("no data pattern binds {name}"),
                    Find::Values(_) => format!("no clause binds {name}"),
                },
                offset,
            ));
        }
    }
    Ok(DatalogQuery {
        clauses,
        variables: reading.variables,
        kinds,
        find,
        inputs: inputs_in,
        rules_input,
        block_attribute,
    })
}

fn parse_clause(
    clause: &Form,
    reading: &mut Reading,
    block_attribute: &mut Option<String>,
) -> Result<Clause, QueryError> {
    let FormKind::Vector(parts) = &clause.kind else {
        return match &clause.kind {
            FormKind::List(parts) => parse_list(clause, parts, reading, block_attribute),
            _ => Err(unsupported(clause.name(), clause.offset)),
        };
    };
    let Some(head) = parts.first() else {
        return Err(unsupported(clause.name(), clause.offset));
    };
    if let FormKind::List(call) = &head.kind {
        return parse_function(call, head, &parts[1..], reading);
    }
    // A data pattern: `[?e :attribute]` or `[?e :attribute v]`.
    let Some(attribute_form) = parts.get(1) else {
        return Err(syntax("a data pattern needs an attribute", clause.offset));
    };
    let attribute = match &attribute_form.kind {
        FormKind::Keyword(k) => Attribute::read(k),
        _ => None,
    }
    .ok_or_else(|| unsupported(attribute_form.name(), attribute_form.offset))?;
    // `_` as the subject, as in Logseq's `all-page-tags` rule, is a variable of its own.
    let wildcard;
    let subject = match is_variable(head) {
        Some(name) => name,
        None if is_wildcard(head) => {
            wildcard = reading.made_name("_");
            &wildcard
        }
        None => return Err(unsupported(head.name(), head.offset)),
    };
    if parts.len() > 3 {
        return Err(unsupported(parts[3].name(), parts[3].offset));
    }
    if attribute.subject() == Some(Kind::Block) && block_attribute.is_none() {
        *block_attribute = Some(attribute_form.name());
    }
    let subject = reading.slot_or_new(subject);
    reading.bound[subject] = true;
    let target = match parts.get(2) {
        None => Target::Any,
        Some(target) if is_wildcard(target) => Target::Any,
        Some(target) => match is_variable(target) {
            Some(name) => {
                let slot = reading.slot_or_new(name);
                reading.bound[slot] = true;
                Target::Var(slot)
            }
            None => Target::Lit(literal(target)?),
        },
    };
    Ok(Clause::Data {
        subject,
        attribute,
        target,
    })
}

/// The clauses of an `or` branch: the clauses of an `(and …)`, or the one clause.
fn branch(form: &Form) -> Vec<Form> {
    match &form.kind {
        FormKind::List(parts) if matches!(parts.first().map(|f| &f.kind), Some(FormKind::Symbol(s)) if s == "and") => {
            parts[1..].to_vec()
        }
        _ => vec![form.clone()],
    }
}

/// The variables of `[?a …]` after `or-join` or `not-join`; Datascript's `[?a]` inside
/// reads as `?a`.
fn join_variables(form: Option<&Form>, head: &Form) -> Result<HashMap<String, Form>, QueryError> {
    let Some(
        form @ Form {
            kind: FormKind::Vector(_),
            ..
        },
    ) = form
    else {
        return Err(syntax(
            format!("{} needs a vector of variables", head.name()),
            head.offset,
        ));
    };
    let mut names = BTreeSet::new();
    variables_in(form, &mut names);
    Ok(names
        .into_iter()
        .map(|name| {
            let symbol = Form {
                offset: form.offset,
                end: form.end,
                kind: FormKind::Symbol(name.clone()),
            };
            (name, symbol)
        })
        .collect())
}

/// `(or …)`, `(or-join …)`, `(not …)`, `(not-join …)` or a rule call.
fn parse_list(
    clause: &Form,
    parts: &[Form],
    reading: &mut Reading,
    block_attribute: &mut Option<String>,
) -> Result<Clause, QueryError> {
    let Some(head) = parts.first() else {
        return Err(unsupported(clause.name(), clause.offset));
    };
    let FormKind::Symbol(name) = &head.kind else {
        return Err(unsupported(head.name(), head.offset));
    };
    let body = &parts[1..];
    match name.as_str() {
        "or" => {
            let branches = body.iter().map(branch).collect();
            parse_or(branches, head, reading, block_attribute)
        }
        "or-join" => {
            let shared = join_variables(body.first(), head)?;
            let branches = body
                .iter()
                .skip(1)
                .map(|form| rename_locals(&branch(form), &shared, reading))
                .collect();
            parse_or(branches, head, reading, block_attribute)
        }
        "not" => {
            let mut names = BTreeSet::new();
            for form in body {
                variables_in(form, &mut names);
            }
            if !names.iter().any(|name| reading.is_bound(name)) {
                return Err(syntax(
                    "not needs a variable that a clause before it binds",
                    head.offset,
                ));
            }
            parse_not(body, reading, block_attribute)
        }
        "not-join" => {
            let shared = join_variables(body.first(), head)?;
            if let Some(name) = shared.keys().find(|name| !reading.is_bound(name)) {
                return Err(syntax(
                    format!("not-join needs {name} bound before it"),
                    head.offset,
                ));
            }
            let renamed = rename_locals(&body[1..], &shared, reading);
            parse_not(&renamed, reading, block_attribute)
        }
        rule => {
            if reading.expanding.iter().any(|r| r == rule) {
                return Err(unsupported(rule.to_owned(), head.offset));
            }
            let definitions: Vec<Rule> = reading
                .rules
                .iter()
                .filter(|r| r.name == rule && r.params.len() == body.len())
                .cloned()
                .collect();
            if definitions.is_empty() {
                return Err(unsupported(rule.to_owned(), head.offset));
            }
            let branches = definitions
                .iter()
                .map(|definition| {
                    let shared: HashMap<String, Form> = definition
                        .params
                        .iter()
                        .cloned()
                        .zip(body.iter().cloned())
                        .collect();
                    let rule_body: Vec<Form> = if definition.built_in {
                        definition.body.iter().map(|f| relocate(f, head)).collect()
                    } else {
                        definition.body.clone()
                    };
                    let names = local_names(&rule_body, &shared, reading, (head.offset, head.end));
                    rule_body.iter().map(|f| substitute(f, &names)).collect()
                })
                .collect();
            reading.expanding.push(rule.to_owned());
            let parsed = parse_or(branches, head, reading, block_attribute);
            reading.expanding.pop();
            parsed
        }
    }
}

/// Branches that each hold when all their clauses hold. After them, a variable is bound
/// when every branch binds it.
fn parse_or(
    branches: Vec<Vec<Form>>,
    head: &Form,
    reading: &mut Reading,
    block_attribute: &mut Option<String>,
) -> Result<Clause, QueryError> {
    if branches.is_empty() {
        return Err(syntax(
            format!("{} needs a clause", head.name()),
            head.offset,
        ));
    }
    let before = reading.bound.clone();
    let mut every: Option<Vec<bool>> = None;
    let mut parsed = Vec::new();
    for forms in branches {
        reading.bound = reading.bound_now(&before);
        let clauses = forms
            .iter()
            .map(|form| parse_clause(form, reading, block_attribute))
            .collect::<Result<Vec<_>, _>>()?;
        let bound = reading.bound.clone();
        every = Some(match every {
            None => bound,
            Some(every) => {
                let every = reading.bound_now(&every);
                every.iter().zip(&bound).map(|(a, b)| *a && *b).collect()
            }
        });
        parsed.push(clauses);
    }
    let before = reading.bound_now(&before);
    let every = reading.bound_now(&every.unwrap_or_default());
    reading.bound = before.iter().zip(&every).map(|(a, b)| *a || *b).collect();
    Ok(Clause::Or(parsed))
}

/// Clauses whose bindings stay inside the `not`.
fn parse_not(
    body: &[Form],
    reading: &mut Reading,
    block_attribute: &mut Option<String>,
) -> Result<Clause, QueryError> {
    let before = reading.bound.clone();
    let clauses = body
        .iter()
        .map(|form| parse_clause(form, reading, block_attribute))
        .collect::<Result<Vec<_>, _>>()?;
    reading.bound = reading.bound_now(&before);
    let origin_name = reading.made_name("not");
    let origin = reading.slot_or_new(&origin_name);
    Ok(Clause::Not { clauses, origin })
}

fn parse_function(
    call: &[Form],
    head: &Form,
    rest: &[Form],
    reading: &mut Reading,
) -> Result<Clause, QueryError> {
    let Some(Form {
        kind: FormKind::Symbol(name),
        ..
    }) = call.first()
    else {
        return Err(unsupported(head.name(), head.offset));
    };
    let function = &call[0];
    let arguments = &call[1..];
    let operands = || {
        arguments
            .iter()
            .map(|argument| reading.operand(argument))
            .collect::<Result<Vec<_>, _>>()
    };
    match name.as_str() {
        "get" | "str" if !rest.is_empty() => {
            let builtin = if name == "get" {
                if !(2..=3).contains(&arguments.len()) {
                    return Err(syntax("get takes two or three arguments", head.offset));
                }
                Builtin::Get
            } else {
                Builtin::Str
            };
            let operands = operands()?;
            let [output] = rest else {
                return Err(unsupported(rest[1].name(), rest[1].offset));
            };
            let Some(variable) = is_variable(output) else {
                return Err(unsupported(output.name(), output.offset));
            };
            if reading.is_bound(variable) {
                return Err(syntax(
                    format!("{} is already bound", written(variable)),
                    output.offset,
                ));
            }
            let slot = reading.slot_or_new(variable);
            reading.bound[slot] = true;
            Ok(Clause::Bind(builtin, operands, slot))
        }
        "get" if rest.is_empty() => {
            if !(2..=3).contains(&arguments.len()) {
                return Err(syntax("get takes two or three arguments", head.offset));
            }
            Ok(Clause::Predicate(Builtin::Get, operands()?))
        }
        "missing?" if rest.is_empty() => {
            let [source, entity, attribute] = arguments else {
                return Err(syntax(
                    "missing? takes $, an entity and an attribute",
                    function.offset,
                ));
            };
            if !matches!(&source.kind, FormKind::Symbol(s) if s == "$") {
                return Err(unsupported(source.name(), source.offset));
            }
            let Operand::Var(slot) = reading.operand(entity)? else {
                return Err(unsupported(entity.name(), entity.offset));
            };
            let attribute = match &attribute.kind {
                FormKind::Keyword(k) => Attribute::read(k),
                _ => None,
            }
            .ok_or_else(|| unsupported(attribute.name(), attribute.offset))?;
            Ok(Clause::Missing(slot, attribute))
        }
        "clojure.string/includes?"
        | "clojure.string/starts-with?"
        | "clojure.string/ends-with?"
            if rest.is_empty() =>
        {
            let operands = operands()?;
            if operands.len() != 2 {
                return Err(syntax(
                    format!("{name} needs two operands"),
                    function.offset,
                ));
            }
            let test = match name.as_str() {
                "clojure.string/includes?" => TextTest::Includes,
                "clojure.string/starts-with?" => TextTest::StartsWith,
                _ => TextTest::EndsWith,
            };
            Ok(Clause::Text(test, operands))
        }
        "contains?" | "=" | "not=" | "<" | ">" | "<=" | ">=" if rest.is_empty() => {
            let operands = operands()?;
            let builtin = match name.as_str() {
                "contains?" => Builtin::Contains,
                "=" => Builtin::Eq,
                "not=" => Builtin::NotEq,
                "<" => Builtin::Lt,
                ">" => Builtin::Gt,
                "<=" => Builtin::Le,
                _ => Builtin::Ge,
            };
            if (builtin == Builtin::Contains && operands.len() != 2) || operands.len() < 2 {
                return Err(syntax(
                    format!("{name} needs two operands"),
                    function.offset,
                ));
            }
            Ok(Clause::Predicate(builtin, operands))
        }
        other => Err(unsupported(other.to_owned(), function.offset)),
    }
}

/// Each slot's kind, from the attributes its patterns use. A variable only
/// `:block/properties` names is a page, as a page query reads it, unless a `missing?` test
/// on a name every page has makes it a block.
fn infer_kinds(clauses: &[Clause], slots: usize) -> Vec<Kind> {
    fn mark(kinds: &mut [Kind], slot: usize, kind: Kind) {
        kinds[slot] = match kinds[slot] {
            Kind::Value => kind,
            same if same == kind => same,
            _ => Kind::Conflict,
        };
    }
    fn walk(clauses: &[Clause], kinds: &mut [Kind], entity: &mut [bool], parent: &mut [bool]) {
        for clause in clauses {
            match clause {
                Clause::Data {
                    subject,
                    attribute,
                    target,
                } => {
                    entity[*subject] = true;
                    if let Some(kind) = attribute.subject() {
                        mark(kinds, *subject, kind);
                    }
                    if let (true, Target::Var(slot)) = (attribute.names_entity(), target) {
                        entity[*slot] = true;
                        // `:block/parent` names a page or a block, so it decides no kind.
                        if attribute.names_page() {
                            mark(kinds, *slot, Kind::Page);
                        } else {
                            parent[*slot] = true;
                        }
                    }
                }
                Clause::Missing(slot, Attribute::Name | Attribute::OriginalName) => {
                    entity[*slot] = true;
                    mark(kinds, *slot, Kind::Block);
                }
                Clause::Or(branches) => {
                    for branch in branches {
                        walk(branch, kinds, entity, parent);
                    }
                }
                // A `not` tests for absence, so what it reads decides no variable's kind.
                Clause::Not { .. } => {}
                _ => {}
            }
        }
    }
    let mut kinds = vec![Kind::Value; slots];
    let mut entity = vec![false; slots];
    let mut parent = vec![false; slots];
    walk(clauses, &mut kinds, &mut entity, &mut parent);
    for ((kind, entity), parent) in kinds.iter_mut().zip(entity).zip(parent) {
        if *kind == Kind::Value {
            if parent {
                *kind = Kind::Conflict;
            } else if entity {
                *kind = Kind::Page;
            }
        }
    }
    kinds
}

/// A day as Logseq's journal-day number, `yyyyMMdd`.
pub fn journal_day_number(day: JournalDate) -> f64 {
    f64::from(day.year()) * 10_000.0 + f64::from(day.month()) * 100.0 + f64::from(day.day())
}

/// A block as Logseq's `pull [*]` and `with-pages` give it, with the keys the subset fills.
pub fn block_value(source: &dyn DatalogSource, block: usize) -> Value {
    let page = source.block_page(block);
    let row = source.page_row(page);
    let mut page_map = vec![
        (Value::keyword("db/id"), Value::Num((page + 1) as f64)),
        (Value::keyword("block/name"), Value::str(&row.name)),
        (
            Value::keyword("block/original-name"),
            Value::str(&row.original_name),
        ),
    ];
    if let Some(day) = source.journal_day(page) {
        page_map.push((
            Value::keyword("block/journal-day"),
            Value::Num(journal_day_number(day)),
        ));
    }
    let mut pairs = vec![
        (
            Value::keyword("db/id"),
            Value::Num(entity_number(source, Found::Block(block)) as f64),
        ),
        (
            Value::keyword("block/content"),
            Value::str(&source.block_content(block)),
        ),
        (Value::keyword("block/page"), Value::Map(Rc::new(page_map))),
        (
            Value::keyword("block/parent"),
            Value::Map(Rc::new(vec![(
                Value::keyword("db/id"),
                entity_value(source, parent_of(source, block)),
            )])),
        ),
    ];
    if let Some(marker) = source.block_marker(block) {
        pairs.push((Value::keyword("block/marker"), Value::str(marker)));
    }
    if let Some(priority) = source.block_priority(block) {
        pairs.push((Value::keyword("block/priority"), Value::str(priority)));
    }
    if let Some(day) = source.block_scheduled(block) {
        pairs.push((
            Value::keyword("block/scheduled"),
            Value::Num(journal_day_number(day)),
        ));
    }
    if let Some(day) = source.block_deadline(block) {
        pairs.push((
            Value::keyword("block/deadline"),
            Value::Num(journal_day_number(day)),
        ));
    }
    let properties = source.block_properties(block);
    for key in ["created-at", "updated-at"] {
        if let Some(time) = block_time(&properties, key) {
            pairs.push((Value::keyword(&format!("block/{key}")), time));
        }
    }
    if !properties.is_empty() {
        pairs.push((
            Value::keyword("block/properties"),
            typed_properties(&properties),
        ));
    }
    Value::Map(Rc::new(pairs))
}

/// A block's `:block/created-at` or `:block/updated-at`, as Logseq 0.10.15's parser gives it
/// (<https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L601-L607>):
/// the property `key` when its typed value is a number, which a value of digits alone is.
fn block_time(properties: &[(String, String)], key: &str) -> Option<Value> {
    if properties.is_empty() {
        return None;
    }
    match get(&typed_properties(properties), &Value::keyword(key)) {
        Ok(number @ Value::Num(_)) => Some(number),
        _ => None,
    }
}

/// A block's `:block/parent`, as Logseq 0.10.15's parser gives it: the block it is a child
/// of, or its page for a block at the top of the page
/// (<https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L700-L766>).
pub fn parent_of(source: &dyn DatalogSource, block: usize) -> Found {
    source
        .block_parent(block)
        .map_or_else(|| Found::Page(source.block_page(block)), Found::Block)
}

/// The `:db/id` of a page or block, as a query reads it.
pub fn entity_value(source: &dyn DatalogSource, found: Found) -> Value {
    Value::Num(entity_number(source, found) as f64)
}

/// The `:db/id` of a page or block.
fn entity_number(source: &dyn DatalogSource, found: Found) -> usize {
    match found {
        Found::Page(page) => page + 1,
        Found::Block(block) => source.page_count() + block + 1,
    }
}

/// The page or block a `:db/id` number names.
fn entity_of(source: &dyn DatalogSource, value: &Value) -> Option<Found> {
    let Value::Num(n) = value else { return None };
    if *n < 1.0 || n.fract() != 0.0 {
        return None;
    }
    let n = *n as usize - 1;
    let pages = source.page_count();
    if n < pages {
        Some(Found::Page(n))
    } else if n - pages < source.block_count() {
        Some(Found::Block(n - pages))
    } else {
        None
    }
}

/// The block a transform's result names by its `:db/id`, when it is a block's map.
pub fn block_of(source: &dyn DatalogSource, value: &Value) -> Option<usize> {
    let Value::Map(_) = value else { return None };
    match entity_of(source, &get(value, &Value::keyword("db/id")).ok()?)? {
        Found::Block(block) => Some(block),
        Found::Page(_) => None,
    }
}

/// An attribute's values on an entity; none when the entity lacks it.
fn values(source: &dyn DatalogSource, entity: Found, attribute: Attribute) -> Vec<Value> {
    let page_number = |page: usize| Value::Num((page + 1) as f64);
    match (entity, attribute) {
        (Found::Page(page), Attribute::Name) => vec![Value::str(&source.page_row(page).name)],
        (Found::Page(page), Attribute::OriginalName) => {
            vec![Value::str(&source.page_row(page).original_name)]
        }
        (Found::Page(page), Attribute::Properties) => {
            let row = source.page_row(page);
            if row.has_properties() {
                vec![row.properties_value()]
            } else {
                Vec::new()
            }
        }
        (Found::Page(page), Attribute::Journal) => {
            vec![Value::Bool(source.journal_day(page).is_some())]
        }
        (Found::Page(page), Attribute::JournalDay) => source
            .journal_day(page)
            .map(|day| Value::Num(journal_day_number(day)))
            .into_iter()
            .collect(),
        (Found::Page(page), Attribute::Tags) => source
            .page_tags(page)
            .into_iter()
            .map(page_number)
            .collect(),
        (Found::Page(page), Attribute::Namespace) => source
            .page_namespace(page)
            .map(page_number)
            .into_iter()
            .collect(),
        (Found::Block(block), Attribute::Scheduled) => source
            .block_scheduled(block)
            .map(|day| Value::Num(journal_day_number(day)))
            .into_iter()
            .collect(),
        (Found::Block(block), Attribute::Deadline) => source
            .block_deadline(block)
            .map(|day| Value::Num(journal_day_number(day)))
            .into_iter()
            .collect(),
        (Found::Block(block), Attribute::Marker) => source
            .block_marker(block)
            .map(Value::str)
            .into_iter()
            .collect(),
        (Found::Block(block), Attribute::Priority) => source
            .block_priority(block)
            .map(Value::str)
            .into_iter()
            .collect(),
        (Found::Block(block), Attribute::Content) => {
            vec![Value::str(&source.block_content(block))]
        }
        (Found::Block(block), Attribute::Page) => vec![page_number(source.block_page(block))],
        (Found::Block(block), Attribute::Parent) => vec![Value::Num(entity_number(
            source,
            parent_of(source, block),
        ) as f64)],
        (Found::Block(block), Attribute::Refs) => source
            .block_refs(block)
            .into_iter()
            .map(page_number)
            .collect(),
        (Found::Block(block), Attribute::PathRefs) => source
            .block_path_refs(block)
            .into_iter()
            .map(page_number)
            .collect(),
        (Found::Block(block), Attribute::Properties) => {
            let properties = source.block_properties(block);
            if properties.is_empty() {
                Vec::new()
            } else {
                vec![typed_properties(&properties)]
            }
        }
        (Found::Block(block), Attribute::CreatedAt | Attribute::UpdatedAt) => {
            let key = if attribute == Attribute::CreatedAt {
                "created-at"
            } else {
                "updated-at"
            };
            block_time(&source.block_properties(block), key)
                .into_iter()
                .collect()
        }
        _ => Vec::new(),
    }
}

type Tuple = Vec<Option<Value>>;

impl DatalogQuery {
    /// The pulled variable's name, or for a values query the first `:find` variable's, for
    /// messages.
    pub fn find_variable(&self) -> &str {
        let slot = match &self.find {
            Find::Pull(slot) => *slot,
            Find::Values(elements) => elements[0].slot(),
        };
        written(&self.variables[slot])
    }

    /// How many inputs `:in` names after `$`, leaving out `%`.
    pub fn input_count(&self) -> usize {
        self.inputs.len()
    }

    /// The position in `:inputs` of the rules `%` names, which are not a value to resolve.
    pub fn rules_input(&self) -> Option<usize> {
        self.rules_input
    }

    /// The first block attribute the query reads, as written, when any variable is a block.
    /// A `missing?` test on `:block/name` reads blocks through `:block/properties`, so that
    /// attribute names the query then.
    pub fn block_attribute(&self) -> Option<&str> {
        self.block_attribute.as_deref().or_else(|| {
            self.kinds
                .iter()
                .any(|kind| matches!(kind, Kind::Block | Kind::Conflict))
                .then_some(":block/properties")
        })
    }

    /// Run over `source` with `inputs` bound to the `:in` variables, charging one step per
    /// binding each clause reads and per entity a scan looks at. A pull answers with each
    /// page and block the pulled variable names, once each, pages first, each kind in source
    /// order. A `:find` of variables and aggregates answers with its tuples' values, as
    /// [`Self::values_of`] gives them.
    pub fn run(
        &self,
        source: &dyn DatalogSource,
        inputs: &[Value],
        meter: &mut Meter,
    ) -> Result<Answer, Thrown> {
        if inputs.len() != self.inputs.len() {
            return Err(Thrown::Error(format!(
                "the query's :in names {} inputs and :inputs gives {}",
                self.inputs.len(),
                inputs.len()
            )));
        }
        let mut start: Tuple = vec![None; self.variables.len()];
        for (slot, value) in self.inputs.iter().zip(inputs) {
            start[*slot] = Some(value.clone());
        }
        let tuples = self.run_clauses(&self.clauses, vec![start], source, meter)?;
        let elements = match &self.find {
            Find::Pull(slot) => {
                let found: BTreeSet<usize> = tuples
                    .iter()
                    .filter_map(|tuple| match &tuple[*slot] {
                        Some(Value::Num(n)) => Some(*n as usize),
                        _ => None,
                    })
                    .collect();
                return Ok(Answer::Found(
                    found
                        .into_iter()
                        .filter_map(|n| entity_of(source, &Value::Num(n as f64)))
                        .collect(),
                ));
            }
            Find::Values(elements) => elements,
        };
        Self::values_of(elements, &tuples, meter).map(Answer::Values)
    }

    /// The values of a `:find` of variables and aggregates, as Datascript 1.5.3 gives them:
    /// each distinct tuple of the `:find` variables once, grouped by the plain variables when
    /// there is an aggregate, one tuple per group. Datascript's set has no order, so the
    /// tuples come in `compare` order, and then flat, as Logseq flattens them.
    fn values_of(
        elements: &[FindElement],
        tuples: &[Tuple],
        meter: &mut Meter,
    ) -> Result<Vec<Value>, Thrown> {
        let mut seen = BTreeSet::new();
        let mut rows: Vec<Vec<Value>> = Vec::new();
        for tuple in tuples {
            meter.charge(1)?;
            let Some(row) = elements
                .iter()
                .map(|element| tuple[element.slot()].clone())
                .collect::<Option<Vec<Value>>>()
            else {
                continue;
            };
            if seen.insert(Value::vector(row.clone()).pr_str()) {
                rows.push(row);
            }
        }
        let aggregated = elements
            .iter()
            .any(|element| matches!(element, FindElement::Aggregate(..)));
        if aggregated {
            let plain: Vec<usize> = (0..elements.len())
                .filter(|&at| matches!(elements[at], FindElement::Var(_)))
                .collect();
            let mut groups: Vec<(String, Vec<Vec<Value>>)> = Vec::new();
            let mut group_of: HashMap<String, usize> = HashMap::new();
            for row in rows {
                let key = Value::vector(plain.iter().map(|&at| row[at].clone()).collect()).pr_str();
                let at = *group_of.entry(key.clone()).or_insert_with(|| {
                    groups.push((key, Vec::new()));
                    groups.len() - 1
                });
                groups[at].1.push(row);
            }
            rows = Vec::new();
            for (_, members) in groups {
                let mut row = Vec::new();
                for (at, element) in elements.iter().enumerate() {
                    row.push(match element {
                        FindElement::Var(_) => members[0][at].clone(),
                        FindElement::Aggregate(aggregate, _) => {
                            let column: Vec<Value> =
                                members.iter().map(|member| member[at].clone()).collect();
                            aggregate.apply(&column, meter)?
                        }
                    });
                }
                rows.push(row);
            }
        }
        rows.sort_by(|a, b| {
            let (a, b) = (Value::vector(a.clone()), Value::vector(b.clone()));
            match compare(&a, &b) {
                Ok(order) => order.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal),
                Err(_) => a.pr_str().cmp(&b.pr_str()),
            }
        });
        Ok(rows.into_iter().flatten().collect())
    }

    fn run_clauses(
        &self,
        clauses: &[Clause],
        mut tuples: Vec<Tuple>,
        source: &dyn DatalogSource,
        meter: &mut Meter,
    ) -> Result<Vec<Tuple>, Thrown> {
        for clause in clauses {
            if tuples.is_empty() {
                break;
            }
            tuples = self.step(clause, tuples, source, meter)?;
        }
        Ok(tuples)
    }

    fn value(operand: &Operand, tuple: &Tuple) -> Value {
        match operand {
            Operand::Var(slot) => tuple[*slot].clone().unwrap_or(Value::Nil),
            Operand::Lit(value) => value.clone(),
        }
    }

    /// The entities a scan for `attribute` reads: those of the kind that has the attribute,
    /// and for `:block/properties`, which both have, those of the slot's kind. A slot that is
    /// a page in one branch of an `or` and a block in another reads both.
    fn entities(
        &self,
        source: &dyn DatalogSource,
        slot: usize,
        attribute: Attribute,
    ) -> Vec<Found> {
        let pages = || (0..source.page_count()).map(Found::Page);
        let blocks = || (0..source.block_count()).map(Found::Block);
        match (attribute.subject(), self.kinds[slot]) {
            (Some(Kind::Block), _) | (None, Kind::Block) => blocks().collect(),
            (None, Kind::Conflict) => pages().chain(blocks()).collect(),
            _ => pages().collect(),
        }
    }

    fn step(
        &self,
        clause: &Clause,
        tuples: Vec<Tuple>,
        source: &dyn DatalogSource,
        meter: &mut Meter,
    ) -> Result<Vec<Tuple>, Thrown> {
        let mut out = Vec::new();
        match clause {
            Clause::Data {
                subject,
                attribute,
                target,
            } => {
                // The entities that have the attribute, read once for a scan.
                let mut scan: Option<Vec<(usize, Vec<Value>)>> = None;
                // For a scan whose target is a bound page: the scan's entries by page.
                let mut by_page: Option<HashMap<u64, Vec<usize>>> = None;
                for tuple in tuples {
                    meter.charge(1)?;
                    if let Some(bound) = &tuple[*subject] {
                        let Some(entity) = entity_of(source, bound) else {
                            continue;
                        };
                        let found = values(source, entity, *attribute);
                        extend(&tuple, None, &found, target, &mut out);
                        continue;
                    }
                    let entries = scan.get_or_insert_with(|| {
                        self.entities(source, *subject, *attribute)
                            .into_iter()
                            .filter_map(|entity| {
                                let found = values(source, entity, *attribute);
                                (!found.is_empty()).then(|| (entity_number(source, entity), found))
                            })
                            .collect()
                    });
                    meter.charge(entries.len() as u64)?;
                    let bound_page = match target {
                        Target::Var(slot) if attribute.names_entity() => match &tuple[*slot] {
                            Some(Value::Num(n)) => Some(*n as u64),
                            Some(_) => continue,
                            None => None,
                        },
                        _ => None,
                    };
                    if let Some(page) = bound_page {
                        let index = by_page.get_or_insert_with(|| {
                            let mut index: HashMap<u64, Vec<usize>> = HashMap::new();
                            for (position, (_, found)) in entries.iter().enumerate() {
                                for value in found {
                                    if let Value::Num(n) = value {
                                        index.entry(*n as u64).or_default().push(position);
                                    }
                                }
                            }
                            index
                        });
                        for &position in index.get(&page).into_iter().flatten() {
                            let mut next = tuple.clone();
                            next[*subject] = Some(Value::Num(entries[position].0 as f64));
                            out.push(next);
                        }
                        continue;
                    }
                    for (number, found) in entries.iter() {
                        extend(&tuple, Some((*subject, *number)), found, target, &mut out);
                    }
                }
            }
            Clause::Bind(builtin, operands, output) => {
                for mut tuple in tuples {
                    meter.charge(1)?;
                    let arguments: Vec<Value> = operands
                        .iter()
                        .map(|operand| Self::value(operand, &tuple))
                        .collect();
                    let found = if *builtin == Builtin::Get && arguments.len() == 2 {
                        get(&arguments[0], &arguments[1])?
                    } else {
                        call_builtin(*builtin, &arguments, meter)?
                    };
                    if matches!(found, Value::Nil) {
                        continue;
                    }
                    tuple[*output] = Some(found);
                    out.push(tuple);
                }
            }
            Clause::Predicate(builtin, operands) => {
                for tuple in tuples {
                    meter.charge(1)?;
                    let arguments: Vec<Value> = operands
                        .iter()
                        .map(|operand| Self::value(operand, &tuple))
                        .collect();
                    // ClojureScript's `contains?` answers false for a string, a number or a
                    // boolean, where the transform language throws.
                    let scalar = *builtin == Builtin::Contains
                        && matches!(
                            arguments.first(),
                            Some(Value::Str(_) | Value::Num(_) | Value::Bool(_))
                        );
                    if !scalar && call_builtin(*builtin, &arguments, meter)?.truthy() {
                        out.push(tuple);
                    }
                }
            }
            Clause::Text(test, operands) => {
                for tuple in tuples {
                    meter.charge(1)?;
                    let holds = match (
                        Self::value(&operands[0], &tuple),
                        Self::value(&operands[1], &tuple),
                    ) {
                        (Value::Str(text), Value::Str(part)) => match test {
                            TextTest::Includes => text.contains(&*part),
                            TextTest::StartsWith => text.starts_with(&*part),
                            TextTest::EndsWith => text.ends_with(&*part),
                        },
                        _ => false,
                    };
                    if holds {
                        out.push(tuple);
                    }
                }
            }
            Clause::Missing(slot, attribute) => {
                for tuple in tuples {
                    meter.charge(1)?;
                    let missing = tuple[*slot]
                        .as_ref()
                        .and_then(|value| entity_of(source, value))
                        .is_some_and(|entity| values(source, entity, *attribute).is_empty());
                    if missing {
                        out.push(tuple);
                    }
                }
            }
            Clause::Or(branches) => {
                for branch in branches {
                    out.extend(self.run_clauses(branch, tuples.clone(), source, meter)?);
                }
            }
            Clause::Not { clauses, origin } => {
                // Number each binding, run the clauses over all of them at once, and keep
                // the bindings no result came from.
                let mut numbered = tuples;
                for (number, tuple) in numbered.iter_mut().enumerate() {
                    tuple[*origin] = Some(Value::Num(number as f64));
                }
                meter.charge(numbered.len() as u64)?;
                let matched: BTreeSet<usize> = self
                    .run_clauses(clauses, numbered.clone(), source, meter)?
                    .iter()
                    .filter_map(|tuple| match &tuple[*origin] {
                        Some(Value::Num(n)) => Some(*n as usize),
                        _ => None,
                    })
                    .collect();
                out = numbered
                    .into_iter()
                    .enumerate()
                    .filter(|(number, _)| !matched.contains(number))
                    .map(|(_, mut tuple)| {
                        tuple[*origin] = None;
                        tuple
                    })
                    .collect();
            }
        }
        Ok(out)
    }
}

/// Push the bindings `tuple` gets from an entity's values of an attribute: one for each
/// value an unbound target takes, or one when a bound target or literal is among them.
/// `subject` binds the scanned entity's number.
fn extend(
    tuple: &Tuple,
    subject: Option<(usize, usize)>,
    found: &[Value],
    target: &Target,
    out: &mut Vec<Tuple>,
) {
    let with_subject = |tuple: &Tuple| {
        let mut next = tuple.clone();
        if let Some((slot, number)) = subject {
            next[slot] = Some(Value::Num(number as f64));
        }
        next
    };
    match target {
        Target::Any => {
            if !found.is_empty() {
                out.push(with_subject(tuple));
            }
        }
        Target::Lit(literal) => {
            if found.iter().any(|value| equal(literal, value)) {
                out.push(with_subject(tuple));
            }
        }
        Target::Var(slot) => match &tuple[*slot] {
            Some(bound) => {
                if found.iter().any(|value| equal(bound, value)) {
                    out.push(with_subject(tuple));
                }
            }
            None => {
                for value in found {
                    let mut next = with_subject(tuple);
                    next[*slot] = Some(value.clone());
                    out.push(next);
                }
            }
        },
    }
}

/// What a query's `:inputs` resolve against.
#[derive(Clone, Debug)]
pub struct InputContext {
    pub today: JournalDate,
    /// The lower-case name of the query's page, for `:query-page`.
    pub query_page: Option<String>,
    /// The lower-case name of the page `:current-page` names.
    pub current_page: Option<String>,
    /// The `:db/id` of the query's own block, for `:current-block`.
    pub current_block: Option<Value>,
    /// The `:db/id` of the parent of the query's own block, for `:parent-block`.
    pub parent_block: Option<Value>,
    /// The current time and the local time zone, for the inputs in milliseconds.
    pub clock: Arc<dyn LocalClock>,
}

/// Resolve the `:inputs` vector as Logseq 0.10.15's `resolve-input` does
/// (<https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L75-L160>).
/// An input Logseq resolves to milliseconds resolves to that local time, read from
/// `context.clock`. An input whose shape Logseq accepts but can't resolve, such as `:+7d-`,
/// is an unsupported-form error naming it. `:current-block` and `:parent-block` stay
/// keywords for a query with no block, as Logseq leaves an input it can't resolve.
/// `rules` is the position of the rules `%` names, which this leaves out.
pub fn resolve_inputs(
    form: &Form,
    context: &InputContext,
    rules: Option<usize>,
) -> Result<Vec<Value>, QueryError> {
    let FormKind::Vector(items) = &form.kind else {
        return Err(unsupported(form.name(), form.offset));
    };
    items
        .iter()
        .enumerate()
        .filter(|(position, _)| Some(*position) != rules)
        .map(|(_, item)| match &item.kind {
            FormKind::Keyword(name) => resolve_keyword(name, context)
                .ok_or_else(|| unsupported(format!(":{name}"), item.offset)),
            // Logseq reads `"[[Work]]"` as the page's lowercase name.
            FormKind::Str(text) => Ok(page_reference(text).map_or_else(
                || Value::str(text.as_str()),
                |page| Value::str(&page.to_lowercase()),
            )),
            _ => literal(item),
        })
        .collect()
}

/// The page a string such as `"[[Work]]"` names, as Logseq's `page-ref/get-page-name` reads it.
fn page_reference(text: &str) -> Option<&str> {
    text.strip_prefix("[[")?
        .strip_suffix("]]")
        .filter(|name| !name.is_empty())
}

/// A keyword input's value; `None` for an input on which Logseq throws an error, such as
/// `:+7d-`.
fn resolve_keyword(name: &str, context: &InputContext) -> Option<Value> {
    let today = context.today;
    let day = |offset: i64| {
        Value::Num(journal_day_number(JournalDate::from_unix_days(
            today.unix_days() + offset,
        )))
    };
    let at = |date: JournalDate, time: TimeOfDay| {
        Some(Value::Num(context.clock.local_millis(date, time) as f64))
    };
    let page = |name: &Option<String>, keyword: &str| {
        Some(
            name.as_deref()
                .map_or_else(|| Value::keyword(keyword), Value::str),
        )
    };
    match name {
        "today" => return Some(day(0)),
        "yesterday" => return Some(day(-1)),
        "tomorrow" => return Some(day(1)),
        "query-page" => return page(&context.query_page, name),
        "current-page" => return page(&context.current_page, name),
        "current-block" | "parent-block" => {
            let block = match name {
                "current-block" => &context.current_block,
                _ => &context.parent_block,
            };
            return Some(block.clone().unwrap_or_else(|| Value::keyword(name)));
        }
        "right-now-ms" => return Some(Value::Num(context.clock.now_millis() as f64)),
        "start-of-today-ms" => return at(today, TimeOfDay::START),
        "end-of-today-ms" => return at(today, TimeOfDay::END),
        _ => {}
    }
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    // `:today-start`, `:today-end` and `:today-1200` and the like are today at that time.
    if let Some(rest) = name.strip_prefix("today-")
        && let Some(time) = time_of_day(rest, None)
    {
        return at(today, time);
    }
    // `:+7d`, `:-2w`, `:+1m`, `:-1y` are dates; `:+7d-ms`, `:-1w-start`, `:+1m-1200` and the
    // like are that date at a time.
    if let Some(rest) = name.strip_prefix('+').or_else(|| name.strip_prefix('-')) {
        let sign = if name.starts_with('+') { 1 } else { -1 };
        let count = rest.bytes().take_while(u8::is_ascii_digit).count();
        let (amount, tail) = rest.split_at(count);
        if count > 0 {
            let mut tail = tail.chars();
            let unit = tail.next();
            let after: String = tail.collect();
            match (unit, after.as_str()) {
                (Some(unit), "") if "dwmy".contains(unit) => {
                    return offset_amount(amount).map(|amount| {
                        Value::Num(journal_day_number(offset_date(today, sign * amount, unit)))
                    });
                }
                // Logseq reads `:+7` and `:+7d-` as dates but can't resolve them.
                (None, _) => return None,
                (Some(unit), after) if "dwmy".contains(unit) => {
                    if let Some(time_part) = after.strip_prefix('-') {
                        if time_part.is_empty() {
                            return None;
                        }
                        if let Some(time) = time_of_day(time_part, Some(sign)) {
                            let amount = offset_amount(amount)?;
                            return at(offset_date(today, sign * amount, unit), time);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    // The older `:7d-before-ms` and `:7d-after-ms` are `:-7d-ms` and `:+7d-ms`.
    for (suffix, sign) in [("d-before-ms", -1), ("d-after-ms", 1)] {
        if let Some(count) = name.strip_suffix(suffix)
            && digits(count)
        {
            let amount = offset_amount(count)?;
            let time = if sign < 0 {
                TimeOfDay::START
            } else {
                TimeOfDay::END
            };
            return at(offset_date(today, sign * amount, 'd'), time);
        }
    }
    // The older `:7d`, `:7d-before` and `:7d-after`.
    let (count, after) = match name.strip_suffix("d-after") {
        Some(count) => (count, true),
        None => (
            name.strip_suffix("d-before")
                .or_else(|| name.strip_suffix('d'))
                .unwrap_or(""),
            false,
        ),
    };
    if digits(count) {
        return offset_amount(count).map(|amount| day(if after { amount } else { -amount }));
    }
    // Logseq hands back a keyword it does not resolve.
    Some(Value::keyword(name))
}

/// The time a suffix such as `start`, `end`, `ms` or `1230` names, as Logseq's
/// `get-ts-units` reads it
/// (<https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L53-L74>):
/// digits padded with zeros to `HHMMSSmmm`, each part capped at its largest value. `ms`
/// is the start of the day after `-` and its end after `+`, and only follows a date
/// (`sign` is `Some`). `None` for any other suffix, which Logseq does not read as a time.
fn time_of_day(suffix: &str, sign: Option<i64>) -> Option<TimeOfDay> {
    match suffix {
        "start" => return Some(TimeOfDay::START),
        "end" => return Some(TimeOfDay::END),
        "ms" => {
            return sign.map(|sign| {
                if sign > 0 {
                    TimeOfDay::END
                } else {
                    TimeOfDay::START
                }
            });
        }
        _ => {}
    }
    if !matches!(suffix.len(), 2 | 4 | 6 | 9) || !suffix.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let padded = format!("{suffix:0<9}");
    let part = |range: std::ops::Range<usize>, most: u32| {
        padded[range]
            .parse::<u32>()
            .map_or(most, |value| value.min(most))
    };
    Some(TimeOfDay::new(
        part(0..2, 23),
        part(2..4, 59),
        part(4..6, 59),
        part(6..9, 999),
    ))
}

/// The count of days, weeks, months or years an input such as `:-7d` moves today by. A
/// count over a million is `None`, an input that can't resolve, so no date arithmetic
/// overflows; Logseq's own dates stop being valid long before that.
fn offset_amount(text: &str) -> Option<i64> {
    text.parse::<i64>()
        .ok()
        .filter(|amount| *amount <= 1_000_000)
}

/// `today` moved by `amount` days, weeks, months or years, a month's day clamped to its last
/// day, as cljs-time's `plus` and `minus` do.
fn offset_date(today: JournalDate, amount: i64, unit: char) -> JournalDate {
    match unit {
        'd' => JournalDate::from_unix_days(today.unix_days() + amount),
        'w' => JournalDate::from_unix_days(today.unix_days() + amount * 7),
        _ => {
            let months = if unit == 'y' { amount * 12 } else { amount };
            let index = i64::from(today.year()) * 12 + i64::from(today.month()) - 1 + months;
            let (year, month) = (
                index.div_euclid(12) as i32,
                (index.rem_euclid(12) + 1) as u8,
            );
            (1..=today.day())
                .rev()
                .find_map(|day| JournalDate::new(year, month, day))
                .unwrap_or(today)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query_form::read_form;
    use crate::query_page::PageRecord;

    const GITPA: &str = r#"[:find (pull ?p [*])
        :where
        [?p :block/name]
        [?p :block/properties ?props]
        [(get ?props :logseq-entity) ?entities]
        [(contains? ?entities "Logseq/Entity/Podcast/Episode")]
        [(get ?props :public) ?public]
        [(= ?public true)]]"#;

    const NOW: &str = r#"[:find (pull ?h [*])
        :in $ ?start ?today
        :where
        [?h :block/marker ?marker]
        [(contains? #{"NOW" "DOING"} ?marker)]
        [?h :block/page ?p]
        [?p :block/journal? true]
        [?p :block/journal-day ?d]
        [(>= ?d ?start)]
        [(<= ?d ?today)]]"#;

    fn parse(source: &str) -> Result<DatalogQuery, QueryError> {
        parse_datalog(&read_form(source, 0).unwrap())
    }

    struct Block {
        page: usize,
        parent: Option<usize>,
        text: &'static str,
        refs: Vec<usize>,
        properties: Vec<(String, String)>,
        scheduled: Option<JournalDate>,
        deadline: Option<JournalDate>,
    }

    /// Pages in name order, and blocks: a marker is the first word when it is one.
    #[derive(Default)]
    struct Source {
        rows: Vec<Rc<Row>>,
        journals: Vec<Option<JournalDate>>,
        blocks: Vec<Block>,
    }

    impl Source {
        fn pages(specs: &[(&str, &[(&str, &str)])]) -> Self {
            let mut records: Vec<PageRecord> = specs
                .iter()
                .map(|(name, properties)| PageRecord {
                    key: (*name).to_owned(),
                    original_name: (*name).to_owned(),
                    properties: properties
                        .iter()
                        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                        .collect(),
                })
                .collect();
            records.sort_by_key(|r| r.original_name.to_lowercase());
            Self {
                journals: vec![None; records.len()],
                rows: records
                    .iter()
                    .enumerate()
                    .map(|(i, r)| Rc::new(Row::new(i, r)))
                    .collect(),
                blocks: Vec::new(),
            }
        }

        fn journal(mut self, page: usize, date: (i32, u8, u8)) -> Self {
            self.journals[page] = JournalDate::new(date.0, date.1, date.2);
            self
        }

        fn block(mut self, page: usize, parent: Option<usize>, text: &'static str) -> Self {
            self.blocks.push(Block {
                page,
                parent,
                text,
                refs: Vec::new(),
                properties: Vec::new(),
                scheduled: None,
                deadline: None,
            });
            self
        }

        fn props(mut self, properties: &[(&str, &str)]) -> Self {
            self.blocks.last_mut().unwrap().properties = properties
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect();
            self
        }

        fn refs(mut self, refs: Vec<usize>) -> Self {
            self.blocks.last_mut().unwrap().refs = refs;
            self
        }

        fn planned(
            mut self,
            scheduled: Option<(i32, u8, u8)>,
            deadline: Option<(i32, u8, u8)>,
        ) -> Self {
            let day = |d: Option<(i32, u8, u8)>| d.and_then(|(y, m, d)| JournalDate::new(y, m, d));
            let block = self.blocks.last_mut().unwrap();
            block.scheduled = day(scheduled);
            block.deadline = day(deadline);
            self
        }
    }

    const MARKERS: &[&str] = &["NOW", "DOING", "TODO", "LATER", "DONE"];

    impl DatalogSource for Source {
        fn page_count(&self) -> usize {
            self.rows.len()
        }
        fn page_row(&self, page: usize) -> Rc<Row> {
            self.rows[page].clone()
        }
        fn journal_day(&self, page: usize) -> Option<JournalDate> {
            self.journals[page]
        }
        fn block_count(&self) -> usize {
            self.blocks.len()
        }
        fn block_page(&self, block: usize) -> usize {
            self.blocks[block].page
        }
        fn block_parent(&self, block: usize) -> Option<usize> {
            self.blocks[block].parent
        }
        fn block_marker(&self, block: usize) -> Option<&str> {
            let word = self.blocks[block].text.split(' ').next()?;
            MARKERS.contains(&word).then_some(word)
        }
        fn block_priority(&self, block: usize) -> Option<&str> {
            let text = self.blocks[block].text;
            let at = text.find("[#")?;
            text.get(at + 2..at + 3)
        }
        fn block_content(&self, block: usize) -> String {
            self.blocks[block].text.to_owned()
        }
        fn block_refs(&self, block: usize) -> Vec<usize> {
            self.blocks[block].refs.clone()
        }
        fn block_path_refs(&self, block: usize) -> Vec<usize> {
            let mut refs = self.blocks[block].refs.clone();
            refs.push(self.blocks[block].page);
            refs
        }
        fn block_properties(&self, block: usize) -> Vec<(String, String)> {
            self.blocks[block].properties.clone()
        }
        fn block_scheduled(&self, block: usize) -> Option<JournalDate> {
            self.blocks[block].scheduled
        }
        fn block_deadline(&self, block: usize) -> Option<JournalDate> {
            self.blocks[block].deadline
        }
        fn page_tags(&self, page: usize) -> Vec<usize> {
            PageLinks::new(&self.rows).tags(page)
        }
        fn page_namespace(&self, page: usize) -> Option<usize> {
            PageLinks::new(&self.rows).namespace(page)
        }
    }

    /// The names of the pages and the text of the blocks a pull finds, or the text of each
    /// value a `:find` of variables and aggregates finds.
    fn run(query: &DatalogQuery, source: &Source, inputs: &[Value]) -> Vec<String> {
        match query.run(source, inputs, &mut Meter::default()).unwrap() {
            Answer::Found(found) => found
                .into_iter()
                .map(|found| match found {
                    Found::Page(page) => source.rows[page].original_name.to_string(),
                    Found::Block(block) => source.blocks[block].text.to_owned(),
                })
                .collect(),
            Answer::Values(values) => values.iter().map(Value::to_text).collect(),
        }
    }

    fn day(y: i32, m: u8, d: u8) -> Value {
        Value::Num(journal_day_number(JournalDate::new(y, m, d).unwrap()))
    }

    #[test]
    fn reads_the_gitpa_form_and_the_now_template() {
        let query = parse(GITPA).unwrap();
        assert_eq!(query.find_variable(), "?p");
        assert_eq!(query.clauses.len(), 6);
        assert_eq!(query.block_attribute(), None);
        let now = parse(NOW).unwrap();
        assert_eq!(now.input_count(), 2);
        assert_eq!(now.block_attribute(), Some(":block/marker"));
    }

    #[test]
    fn rejects_unbound_variables_and_unsupported_forms() {
        let source = "[:find (pull ?p [*]) :where [(get ?props :kind) ?kinds] [?p :block/name]]";
        let error = parse(source).unwrap_err();
        assert_eq!(
            error.kind,
            QueryErrorKind::Syntax("unbound variable ?props".into())
        );
        assert_eq!(error.offset, source.find("?props").unwrap());
        for (source, name) in [
            ("[:find (pull ?p [*]) :in ?x :where [?p :block/name]]", "?x"),
            (
                "[:find (pull ?p [:block/name]) :where [?p :block/name]]",
                "(",
            ),
            (
                "[:find (median ?d) :where [?p :block/journal-day ?d]]",
                "median",
            ),
            ("[:find ?n . :where [?p :block/name ?n]]", "."),
            ("[:find (pull ?p [*]) ?n :where [?p :block/name ?n]]", "?n"),
            (
                "[:find (pull ?p [*]) :where [?p :block/name ?n] [(subs ?n 1) ?s]]",
                "subs",
            ),
            (
                "[:find (pull ?p [*]) :where [?p :block/name ?n] [(re-find ?n \"x\")]]",
                "re-find",
            ),
            (
                "[:find (pull ?p [*]) :where [?p :block/uuid]]",
                ":block/uuid",
            ),
            (
                "[:find (pull ?p [*]) :with ?x :where [?p :block/name]]",
                ":with",
            ),
        ] {
            let error = parse(source).unwrap_err();
            assert_eq!(
                error.kind,
                QueryErrorKind::Unsupported(name.to_owned()),
                "{source}"
            );
        }
        // Reading a variable before a pattern binds it.
        assert!(matches!(
            parse("[:find (pull ?p [*]) :where [(= ?p 1)] [?p :block/name]]")
                .unwrap_err()
                .kind,
            QueryErrorKind::Syntax(_)
        ));
        // No pattern binds the pulled variable.
        assert!(matches!(
            parse("[:find (pull ?p [*]) :where]").unwrap_err().kind,
            QueryErrorKind::Syntax(_)
        ));
    }

    #[test]
    fn gitpa_form_keeps_public_episodes_of_the_type() {
        let source = Source::pages(&[
            (
                "Ep/One",
                &[
                    ("logseq-entity", "[[Logseq/Entity/Podcast/Episode]]"),
                    ("public", "true"),
                ],
            ),
            (
                "Ep/Two",
                &[
                    ("logseq-entity", "[[Logseq/Entity/Podcast/Episode]]"),
                    ("public", "false"),
                ],
            ),
            (
                "Ep/Three",
                &[
                    ("logseq-entity", "[[Logseq/Entity/Podcast/Episode]]"),
                    ("public", "\"true\""),
                ],
            ),
            (
                "Ep/Four",
                &[("logseq-entity", "[[Logseq/Entity/Podcast/Episode]]")],
            ),
            (
                "Ep/Five",
                &[("logseq-entity", "[[Other/Type]]"), ("public", "true")],
            ),
            ("Ep/Six", &[("public", "true")]),
            ("No properties", &[]),
            (
                "Ep/Seven",
                &[
                    (
                        "logseq-entity",
                        "[[Other/Type]], [[Logseq/Entity/Podcast/Episode]]",
                    ),
                    ("public", "true"),
                ],
            ),
        ]);
        assert_eq!(
            run(&parse(GITPA).unwrap(), &source, &[]),
            ["Ep/One", "Ep/Seven"]
        );
    }

    #[test]
    fn set_membership_keeps_the_case_written() {
        let source = Source::pages(&[("A", &[("kind", "[[Kind/A]], [[Kind/B]]")])]);
        let yes = parse("[:find (pull ?p [*]) :where [?p :block/properties ?q] [(get ?q :kind) ?k] [(contains? ?k \"Kind/B\")]]").unwrap();
        let no = parse("[:find (pull ?p [*]) :where [?p :block/properties ?q] [(get ?q :kind) ?k] [(contains? ?k \"kind/b\")]]").unwrap();
        assert_eq!(run(&yes, &source, &[]).len(), 1);
        assert_eq!(run(&no, &source, &[]).len(), 0);
    }

    #[test]
    fn patterns_with_literals_and_variables() {
        let source = Source::pages(&[("Alpha", &[]), ("Beta", &[("x", "1")])]);
        let by_name = parse("[:find (pull ?p [*]) :where [?p :block/name \"beta\"]]").unwrap();
        assert_eq!(run(&by_name, &source, &[]), ["Beta"]);
        let by_original =
            parse("[:find (pull ?p [*]) :where [?p :block/original-name ?n] [(= ?n \"Alpha\")]]")
                .unwrap();
        assert_eq!(run(&by_original, &source, &[]), ["Alpha"]);
        let all = parse("[:find (pull ?p [*]) :where [?p :block/name _]]").unwrap();
        assert_eq!(run(&all, &source, &[]), ["Alpha", "Beta"]);
        let numbers = parse(
            "[:find (pull ?p [*]) :where [?p :block/properties ?q] [(get ?q :x) ?x] [(not= ?x 2)]]",
        )
        .unwrap();
        assert_eq!(run(&numbers, &source, &[]), ["Beta"]);
    }

    #[test]
    fn rows_come_back_in_the_order_given_and_cost_steps() {
        let source = Source::pages(&[("b", &[]), ("a", &[]), ("C", &[])]);
        let query = parse("[:find (pull ?p [*]) :where [?p :block/name]]").unwrap();
        let mut meter = Meter::default();
        let found = query.run(&source, &[], &mut meter).unwrap();
        assert_eq!(
            found,
            Answer::Found(vec![Found::Page(0), Found::Page(1), Found::Page(2)])
        );
        assert_eq!(meter.steps(), 4);
        let mut meter = Meter::with_limit(2);
        assert_eq!(
            query.run(&source, &[], &mut meter).unwrap_err(),
            Thrown::Limit(crate::query_script::Limit::Steps)
        );
    }

    /// Two journals and a page, with tasks on each.
    fn tasks() -> Source {
        Source::pages(&[
            ("Dec 13th, 2026", &[]),
            ("Dec 14th, 2026", &[]),
            ("Work", &[]),
        ])
        .journal(0, (2026, 12, 13))
        .journal(1, (2026, 12, 14))
        .block(0, None, "NOW Too old")
        .block(1, None, "DOING [#B] Review")
        .block(1, Some(1), "NOW Child")
        .block(1, None, "TODO Later")
        .block(2, None, "NOW Elsewhere")
        .refs(vec![1])
    }

    #[test]
    fn the_now_template_finds_tasks_in_progress_on_recent_journals() {
        let now = parse(NOW).unwrap();
        assert_eq!(
            run(&now, &tasks(), &[day(2026, 12, 14), day(2026, 12, 28)]),
            ["DOING [#B] Review", "NOW Child"]
        );
        assert_eq!(
            now.run(&tasks(), &[day(2026, 12, 14)], &mut Meter::default())
                .unwrap_err(),
            Thrown::Error("the query's :in names 2 inputs and :inputs gives 1".into())
        );
    }

    #[test]
    fn a_block_joins_its_page_and_its_references() {
        let on_work =
            parse("[:find (pull ?b [*]) :where [?p :block/name \"work\"] [?b :block/page ?p]]")
                .unwrap();
        assert_eq!(run(&on_work, &tasks(), &[]), ["NOW Elsewhere"]);
        let linking = parse(
            "[:find (pull ?b [*]) :where [?b :block/refs ?p] [?p :block/original-name \"Dec 14th, 2026\"]]",
        )
        .unwrap();
        assert_eq!(run(&linking, &tasks(), &[]), ["NOW Elsewhere"]);
        let pages_with_tasks =
            parse("[:find (pull ?p [*]) :where [?b :block/marker \"TODO\"] [?b :block/page ?p]]")
                .unwrap();
        assert_eq!(run(&pages_with_tasks, &tasks(), &[]), ["Dec 14th, 2026"]);
        let content =
            parse("[:find (pull ?b [*]) :where [?b :block/content ?c] [(= ?c \"TODO Later\")]]")
                .unwrap();
        assert_eq!(run(&content, &tasks(), &[]), ["TODO Later"]);
    }

    #[test]
    fn a_variable_that_is_both_a_page_and_a_block_matches_nothing() {
        let both =
            parse("[:find (pull ?b [*]) :where [?b :block/marker] [?b :block/name]]").unwrap();
        assert!(run(&both, &tasks(), &[]).is_empty());
    }

    #[test]
    fn a_block_reaches_the_transform_as_logseqs_map() {
        let source = tasks();
        let value = block_value(&source, 1);
        let field = |key: &str| get(&value, &Value::keyword(key)).unwrap();
        assert_eq!(field("block/marker"), Value::str("DOING"));
        assert_eq!(field("block/priority"), Value::str("B"));
        assert_eq!(field("block/content"), Value::str("DOING [#B] Review"));
        assert_eq!(
            get(&field("block/page"), &Value::keyword("block/journal-day")).unwrap(),
            day(2026, 12, 14)
        );
        assert_eq!(block_of(&source, &value), Some(1));
        assert_eq!(field("block/properties"), Value::Nil);
    }

    fn inputs(text: &str) -> Result<Vec<Value>, QueryError> {
        resolve_inputs(
            &read_form(text, 0).unwrap(),
            &InputContext {
                today: JournalDate::new(2026, 1, 31).unwrap(),
                query_page: Some("work".into()),
                current_page: None,
                current_block: None,
                parent_block: None,
                clock: Arc::new(crate::query_clock::UtcClock),
            },
            None,
        )
    }

    #[test]
    fn inputs_resolve_as_logseq_resolves_them() {
        assert_eq!(
            inputs("[:today :yesterday :tomorrow :14d :7d-after :3d-before]").unwrap(),
            [
                day(2026, 1, 31),
                day(2026, 1, 30),
                day(2026, 2, 1),
                day(2026, 1, 17),
                day(2026, 2, 7),
                day(2026, 1, 28)
            ]
        );
        assert_eq!(
            inputs("[:-1w :+1m :-1y :+2d]").unwrap(),
            [
                day(2026, 1, 24),
                day(2026, 2, 28),
                day(2025, 1, 31),
                day(2026, 2, 2)
            ]
        );
        assert_eq!(
            inputs("[:query-page :current-page :other \"x\" 3 true]").unwrap(),
            [
                Value::str("work"),
                Value::keyword("current-page"),
                Value::keyword("other"),
                Value::str("x"),
                Value::Num(3.0),
                Value::Bool(true)
            ]
        );
        // Logseq reads these as dates or times but can't resolve them.
        // An offset too large for any date stops the query instead of overflowing.
        for input in [
            ":+7",
            ":+7d-",
            ":-1w-",
            ":+200000000000d-ms",
            ":-9999999999w",
            ":2000000d",
        ] {
            assert_eq!(
                inputs(&format!("[{input}]")).unwrap_err().kind,
                QueryErrorKind::Unsupported(input.to_owned()),
                "{input}"
            );
        }
    }

    /// The inputs resolved on 2026-12-29 by a clock stopped at `now`, `utc_offset` seconds
    /// east of UTC.
    fn inputs_at(text: &str, now: i64, utc_offset: i64) -> Vec<Value> {
        resolve_inputs(
            &read_form(text, 0).unwrap(),
            &InputContext {
                today: JournalDate::new(2026, 12, 29).unwrap(),
                query_page: None,
                current_page: None,
                current_block: None,
                parent_block: None,
                clock: Arc::new(crate::query_clock::FixedClock { now, utc_offset }),
            },
            None,
        )
        .unwrap()
    }

    fn ms(n: i64) -> Value {
        Value::Num(n as f64)
    }

    #[test]
    fn millisecond_inputs_of_today_are_local_times() {
        assert_eq!(
            inputs_at(
                "[:today-start :today-end :start-of-today-ms :end-of-today-ms :today-1230 :today-99]",
                0,
                0
            ),
            [
                ms(1798502400000),
                ms(1798588799999),
                ms(1798502400000),
                ms(1798588799999),
                ms(1798547400000),
                ms(1798585200000),
            ]
        );
        assert_eq!(
            inputs_at("[:today-123456 :today-235960999]", 0, 0),
            [ms(1798547696000), ms(1798588799999),]
        );
        // Five hours west of UTC, local midnight is 05:00 UTC.
        assert_eq!(
            inputs_at("[:today-start]", 0, -5 * 3_600),
            [ms(1798520400000)]
        );
    }

    #[test]
    fn millisecond_inputs_from_today_are_local_times() {
        assert_eq!(
            inputs_at(
                "[:-1w-ms :+1w-ms :-1m-start :+1d-1200 :7d-before-ms :2d-after-ms :-1y-end :-1w-123456789]",
                0,
                0
            ),
            [
                ms(1797897600000),
                ms(1799193599999),
                ms(1795910400000),
                ms(1798632000000),
                ms(1797897600000),
                ms(1798761599999),
                ms(1767052799999),
                ms(1797942896789),
            ]
        );
        assert_eq!(
            inputs_at("[:right-now-ms]", 1_798_545_600_000, 0),
            [ms(1_798_545_600_000)]
        );
    }

    /// A page with blocks whose `created-at::` and `updated-at::` are written in each way
    /// Logseq reads or ignores.
    fn timed() -> Source {
        Source::pages(&[("Work", &[])])
            .block(0, None, "TODO b")
            .props(&[
                ("created-at", "1609244764756"),
                ("updated-at", "1609246099894"),
            ])
            .block(0, None, "TODO a")
            .props(&[("Created_At", "1609244703085")])
            .block(0, None, "TODO dated")
            .props(&[("created-at", "2026-12-29")])
            .block(0, None, "TODO plain")
    }

    #[test]
    fn a_blocks_times_come_from_its_whole_number_properties() {
        let source = timed();
        let query =
            parse("[:find (pull ?b [*]) :where [?b :block/created-at ?t] [(> ?t 1609244703085)]]")
                .unwrap();
        assert_eq!(query.block_attribute(), Some(":block/created-at"));
        assert_eq!(run(&query, &source, &[]), ["TODO b"]);
        let all = parse("[:find (pull ?b [*]) :where [?b :block/created-at]]").unwrap();
        assert_eq!(run(&all, &source, &[]), ["TODO b", "TODO a"]);
        let updated = parse("[:find ?u :where [?b :block/updated-at ?u]]").unwrap();
        assert_eq!(run(&updated, &source, &[]), ["1609246099894"]);
        // A pulled block holds its times, and a block without one holds none.
        let time = |block, key| get(&block_value(&source, block), &Value::keyword(key)).unwrap();
        assert_eq!(time(0, "block/created-at"), Value::Num(1609244764756.0));
        assert_eq!(time(0, "block/updated-at"), Value::Num(1609246099894.0));
        assert_eq!(time(1, "block/created-at"), Value::Num(1609244703085.0));
        assert_eq!(time(2, "block/created-at"), Value::Nil);
        assert_eq!(time(3, "block/created-at"), Value::Nil);
    }

    #[test]
    fn a_page_has_no_times() {
        let query = parse(
            "[:find (pull ?p [*]) :where [?p :block/name \"work\"] [?p :block/created-at ?t]]",
        )
        .unwrap();
        assert!(run(&query, &timed(), &[]).is_empty());
    }

    #[test]
    fn a_page_reference_string_is_the_pages_lowercase_name() {
        assert_eq!(
            inputs(r#"["[[Work/Plans]]" "[[]]" "Work"]"#).unwrap(),
            [
                Value::str("work/plans"),
                Value::str("[[]]"),
                Value::str("Work")
            ]
        );
    }

    #[test]
    fn a_keyword_logseq_has_no_rule_for_stays_a_keyword() {
        for input in [
            "today-foo",
            "today-ms",
            "release-ms",
            "-1w-foo",
            "+-7d",
            "++7d",
            "-é",
            "+7é",
            "7é",
            "-d",
        ] {
            assert_eq!(
                inputs(&format!("[:{input}]")).unwrap(),
                [Value::keyword(input)],
                "{input}"
            );
        }
    }

    /// Read a query with the map's `:rules` and `:inputs`, as `parse_advanced` passes them.
    fn parse_map(
        query: &str,
        rules: Option<&str>,
        inputs: Option<&str>,
    ) -> Result<DatalogQuery, QueryError> {
        let rules = rules.map(|text| read_form(text, 0).unwrap());
        let inputs = inputs.map(|text| read_form(text, 0).unwrap());
        parse_datalog_with(
            &read_form(query, 0).unwrap(),
            rules.as_ref(),
            inputs.as_ref(),
        )
    }

    /// A page of tasks and notes, and a page that links `Work`.
    fn work() -> Source {
        Source::pages(&[("Home", &[]), ("Work", &[])])
            .block(1, None, "TODO Write")
            .block(1, None, "DONE Paid")
            .block(1, None, "DOING Review")
            .block(1, None, "LATER Read")
            .block(0, None, "Plan [[Work]]")
            .refs(vec![1])
            .block(0, None, "NOW Draft")
    }

    #[test]
    fn not_drops_the_bindings_its_clauses_match() {
        let query = parse(
            r#"[:find (pull ?b [*]) :where [?b :block/marker ?m] (not [(contains? #{"DONE" "CANCELED"} ?m)])]"#,
        )
        .unwrap();
        assert_eq!(
            run(&query, &work(), &[]),
            ["TODO Write", "DOING Review", "LATER Read", "NOW Draft"]
        );
    }

    #[test]
    fn or_keeps_what_any_branch_matches() {
        let query = parse(
            r#"[:find (pull ?b [*]) :where (or [?b :block/marker "TODO"] [?b :block/marker "DOING"])]"#,
        )
        .unwrap();
        assert_eq!(run(&query, &work(), &[]), ["TODO Write", "DOING Review"]);
    }

    #[test]
    fn or_join_shares_only_its_variables() {
        let query = parse(
            r#"[:find (pull ?b [*]) :where [?b :block/content] (or-join [?b] [?b :block/marker "NOW"] (and [?b :block/refs ?p] [?p :block/name "work"]))]"#,
        )
        .unwrap();
        assert_eq!(run(&query, &work(), &[]), ["Plan [[Work]]", "NOW Draft"]);
    }

    #[test]
    fn not_join_tests_a_pages_blocks() {
        let query = parse(
            r#"[:find (pull ?p [*]) :where [?p :block/name] (not-join [?p] [?b :block/page ?p] [?b :block/marker "TODO"])]"#,
        )
        .unwrap();
        assert_eq!(run(&query, &work(), &[]), ["Home"]);
    }

    #[test]
    fn rules_come_from_the_maps_rules() {
        let query = parse_map(
            r#"[:find (pull ?b [*]) :in $ % :where (starts-with ?b "Plan")]"#,
            Some(
                r#"[[(starts-with ?b ?substr) [?b :block/content ?content] [(clojure.string/starts-with? ?content ?substr)]]]"#,
            ),
            None,
        )
        .unwrap();
        assert_eq!(query.rules_input(), None);
        assert_eq!(run(&query, &work(), &[]), ["Plan [[Work]]"]);
    }

    #[test]
    fn rules_come_from_the_input_percent_names() {
        let inputs = r#"["TODO" [[(not-task ?b) (not [?b :block/marker _])]]]"#;
        let query = parse_map(
            "[:find (pull ?b [*]) :in $ ?query % :where (block-content ?b ?query) (not-task ?b)]",
            None,
            Some(inputs),
        )
        .unwrap();
        assert_eq!(query.rules_input(), Some(1));
        let source = Source::pages(&[("Work", &[])])
            .block(0, None, "TODO Write")
            .block(0, None, "Rename TODO lists");
        let resolved = resolve_inputs(
            &read_form(inputs, 0).unwrap(),
            &InputContext {
                today: JournalDate::new(2026, 12, 28).unwrap(),
                query_page: None,
                current_page: None,
                current_block: None,
                parent_block: None,
                clock: Arc::new(crate::query_clock::UtcClock),
            },
            query.rules_input(),
        )
        .unwrap();
        assert_eq!(run(&query, &source, &resolved), ["Rename TODO lists"]);
    }

    #[test]
    fn logseqs_built_in_rules_join_a_query_that_names_them() {
        let query = parse(
            r#"[:find (pull ?b [*]) :in $ ?start ?today :where (task ?b #{"NOW" "DOING"}) (between ?b ?start ?today)]"#,
        )
        .unwrap();
        assert_eq!(
            run(&query, &tasks(), &[day(2026, 12, 14), day(2026, 12, 28)]),
            ["DOING [#B] Review", "NOW Child"]
        );
        // A block's path references hold its page, so every block on `Work` matches too.
        let page_ref = parse(r#"[:find (pull ?b [*]) :where (page-ref ?b "work")]"#).unwrap();
        assert_eq!(
            run(&page_ref, &work(), &[]),
            [
                "TODO Write",
                "DONE Paid",
                "DOING Review",
                "LATER Read",
                "Plan [[Work]]"
            ]
        );
        let on_page = parse(r#"[:find (pull ?b [*]) :where (page ?b "home")]"#).unwrap();
        assert_eq!(run(&on_page, &work(), &[]), ["Plan [[Work]]", "NOW Draft"]);
    }

    #[test]
    fn scheduled_and_deadline_hold_the_planning_day() {
        let source = Source::pages(&[("Work", &[])])
            .block(0, None, "TODO Soon")
            .planned(Some((2026, 12, 30)), None)
            .block(0, None, "TODO Due")
            .planned(None, Some((2027, 1, 2)))
            .block(0, None, "TODO Later")
            .planned(Some((2027, 2, 1)), None)
            .block(0, None, "TODO Undated");
        // Logseq's guide: "Next 7 days' deadline or schedule".
        let query = parse(
            "[:find (pull ?block [*]) :in $ ?start ?next :where \
             (or [?block :block/scheduled ?d] [?block :block/deadline ?d]) \
             [(> ?d ?start)] [(< ?d ?next)]]",
        )
        .unwrap();
        assert_eq!(query.block_attribute(), Some(":block/scheduled"));
        assert_eq!(
            run(&query, &source, &[day(2026, 12, 29), day(2027, 1, 5)]),
            ["TODO Soon", "TODO Due"]
        );
        let pulled = block_value(&source, 0);
        assert_eq!(
            get(&pulled, &Value::keyword("block/scheduled")).unwrap(),
            day(2026, 12, 30)
        );
        assert_eq!(
            get(&block_value(&source, 3), &Value::keyword("block/scheduled")).unwrap(),
            Value::Nil
        );
    }

    #[test]
    fn tags_link_a_page_to_the_pages_its_tags_property_names() {
        let source = Source::pages(&[
            ("Book", &[]),
            ("Dune", &[("tags", "[[Book]], sci-fi")]),
            ("Rust", &[("tags", "language")]),
            ("sci-fi", &[]),
        ]);
        // Logseq's guide: "All pages that have a tag", with the name pulled.
        let pattern = parse(
            "[:find (pull ?p [*]) :in $ ?tag :where [?t :block/name ?tag] [?p :block/tags ?t]]",
        )
        .unwrap();
        assert_eq!(pattern.block_attribute(), None);
        assert_eq!(run(&pattern, &source, &[Value::str("book")]), ["Dune"]);
        let tags = parse(r#"[:find (pull ?p [*]) :where (page-tags ?p #{"sci-fi" "x"})]"#).unwrap();
        assert_eq!(run(&tags, &source, &[]), ["Dune"]);
        // `language` names no page, so it links nothing.
        let all = parse("[:find (pull ?p [*]) :where (all-page-tags ?p)]").unwrap();
        assert_eq!(run(&all, &source, &[]), ["Book", "sci-fi"]);
    }

    #[test]
    fn a_comma_inside_a_link_belongs_to_the_tag() {
        assert_eq!(
            crate::query_page::tag_names("[[Dec 29th, 2026]], sci-fi")
                .into_iter()
                .collect::<BTreeSet<_>>(),
            BTreeSet::from(["Dec 29th, 2026".to_owned(), "sci-fi".to_owned()])
        );
    }

    #[test]
    fn a_url_or_a_relative_path_has_no_namespace() {
        assert_eq!(logseq_namespace_parent("https://x.org/a"), None);
        assert_eq!(logseq_namespace_parent("./notes/a"), None);
        assert_eq!(logseq_namespace_parent("/Project/Plan/"), Some("Project"));
        assert_eq!(logseq_namespace_parent("[[a]]/b"), None);
    }

    #[test]
    fn namespace_links_a_page_to_its_parent() {
        let source = Source::pages(&[
            ("Omarchy", &[]),
            ("Omarchy/Hypothesis", &[]),
            ("Omarchy/Hypothesis/Memory", &[("status", "open")]),
            ("Omarchy/Hypothesis/Theme", &[("status", "refuted")]),
        ]);
        // The advanced form of `(and (namespace "Omarchy/Hypothesis") (page-property :status "open"))`.
        let query = parse(
            r#"[:find (pull ?p [*]) :where (namespace ?p "omarchy/hypothesis") (page-property ?p :status "open")]"#,
        )
        .unwrap();
        assert_eq!(run(&query, &source, &[]), ["Omarchy/Hypothesis/Memory"]);
        let parent = parse(
            r#"[:find (pull ?parent [*]) :where [?p :block/name "omarchy/hypothesis/theme"] [?p :block/namespace ?parent]]"#,
        )
        .unwrap();
        assert_eq!(run(&parent, &source, &[]), ["Omarchy/Hypothesis"]);
    }

    #[test]
    fn the_property_rules_read_blocks_and_pages() {
        let source = Source::pages(&[("Dune", &[("type", "[[book]]")]), ("Langs", &[])])
            .block(1, None, "Rust")
            .props(&[("type", "programming_lang")])
            .block(1, None, "Notes")
            .props(&[("type", "notes")]);
        let property =
            parse(r#"[:find (pull ?b [*]) :where (property ?b :type "programming_lang")]"#)
                .unwrap();
        assert_eq!(run(&property, &source, &[]), ["Rust"]);
        let has = parse("[:find (pull ?b [*]) :where (has-property ?b :type)]").unwrap();
        assert_eq!(run(&has, &source, &[]), ["Rust", "Notes"]);
        let page =
            parse(r#"[:find (pull ?p [*]) :where (page-property ?p :type "book")]"#).unwrap();
        assert_eq!(run(&page, &source, &[]), ["Dune"]);
        let has_page = parse("[:find (pull ?p [*]) :where (has-page-property ?p :type)]").unwrap();
        assert_eq!(run(&has_page, &source, &[]), ["Dune"]);
    }

    #[test]
    fn an_error_in_a_built_in_rule_points_into_the_call() {
        let source = "[:find (pull ?b [*]) :where (between ?b ?start ?end)]";
        let error = parse(source).unwrap_err();
        assert!(
            matches!(&error.kind, QueryErrorKind::Syntax(message) if message.contains("?start")),
            "{error:?}"
        );
        assert_eq!(error.offset, source.find("?start").unwrap());
    }

    #[test]
    fn rules_that_cannot_run_are_errors() {
        // A rule the query was not given.
        let error =
            parse(r#"[:find (pull ?b [*]) :where (starts-with ?b "https://")]"#).unwrap_err();
        assert_eq!(
            error.kind,
            QueryErrorKind::Unsupported("starts-with".into())
        );
        // A rule that calls itself.
        let error = parse_map(
            "[:find (pull ?b [*]) :in $ % :where [?b :block/content] (ancestor ?b ?b)]",
            Some("[[(ancestor ?a ?b) [?a :block/refs ?c] (ancestor ?c ?b)]]"),
            None,
        )
        .unwrap_err();
        assert_eq!(error.kind, QueryErrorKind::Unsupported("ancestor".into()));
        // `:rules` with nowhere to go.
        let error = parse_map(
            r#"[:find (pull ?b [*]) :where [?b :block/marker "TODO"]]"#,
            Some("[[(x ?b) [?b :block/content]]]"),
            None,
        )
        .unwrap_err();
        assert_eq!(
            error.kind,
            QueryErrorKind::Syntax(":in names no % for the map's :rules".into())
        );
        // `%` with no rules.
        assert!(matches!(
            parse("[:find (pull ?p [*]) :in $ % :where [?p :block/name]]")
                .unwrap_err()
                .kind,
            QueryErrorKind::Syntax(_)
        ));
    }

    #[test]
    fn not_and_and_need_their_place() {
        let error = parse(
            r#"[:find (pull ?b [*]) :where (not [?b :block/marker "DONE"]) [?b :block/content]]"#,
        )
        .unwrap_err();
        assert!(
            matches!(&error.kind, QueryErrorKind::Syntax(message) if message.starts_with("not ")),
            "{error:?}"
        );
        let error =
            parse("[:find (pull ?p [*]) :where [?p :block/name] (not-join [?q] [?q :block/name])]")
                .unwrap_err();
        assert!(matches!(&error.kind, QueryErrorKind::Syntax(message) if message.contains("?q")));
        let error = parse("[:find (pull ?p [*]) :where (and [?p :block/name])]").unwrap_err();
        assert_eq!(error.kind, QueryErrorKind::Unsupported("and".into()));
    }

    #[test]
    fn string_tests_and_missing() {
        let starts = parse(r#"[:find (pull ?b [*]) :where [?b :block/content ?c] [(clojure.string/ends-with? ?c "Read")]]"#).unwrap();
        assert_eq!(run(&starts, &work(), &[]), ["LATER Read"]);
        let unmarked = parse(
            "[:find (pull ?b [*]) :where [?b :block/content] [(missing? $ ?b :block/marker)]]",
        )
        .unwrap();
        assert_eq!(run(&unmarked, &work(), &[]), ["Plan [[Work]]"]);
    }

    #[test]
    fn a_variable_can_be_a_page_in_one_branch_and_a_block_in_another() {
        let either = parse(
            r#"[:find (pull ?e [*]) :where (or [?e :block/name "work"] [?e :block/marker "TODO"])]"#,
        )
        .unwrap();
        assert_eq!(run(&either, &work(), &[]), ["Work", "TODO Write"]);
        let not_a_page =
            parse("[:find (pull ?e [*]) :where [?e :block/marker] (not [?e :block/name])]")
                .unwrap();
        assert_eq!(run(&not_a_page, &work(), &[]).len(), 5);
    }

    #[test]
    fn what_a_not_reads_decides_no_kind() {
        let source = Source::pages(&[("Dune", &[("type", "book")]), ("Langs", &[])])
            .block(1, None, "Rust")
            .props(&[("type", "x")]);
        let query = parse(
            r#"[:find (pull ?p [*]) :where [?p :block/properties ?x] (not [?p :block/marker "TODO"])]"#,
        )
        .unwrap();
        assert_eq!(run(&query, &source, &[]), ["Dune"]);
        // The publisher still sees the block attribute inside the `not`.
        assert_eq!(query.block_attribute(), Some(":block/marker"));
    }

    #[test]
    fn a_rule_head_keeps_its_bracketed_variables_in_order() {
        let query = parse_map(
            r#"[:find (pull ?b [*]) :in $ % :where (r ?b "TODO")]"#,
            Some("[[(r [?z ?a]) [?z :block/marker ?a]]]"),
            None,
        )
        .unwrap();
        assert_eq!(run(&query, &work(), &[]), ["TODO Write"]);
    }

    #[test]
    fn a_message_names_a_rules_variable_as_written() {
        let error = parse_map(
            "[:find (pull ?b [*]) :in $ % :where [?b :block/marker] (r ?b)]",
            Some("[[(r ?b) [(get ?prop :x) ?v]]]"),
            None,
        )
        .unwrap_err();
        assert_eq!(
            error.kind,
            QueryErrorKind::Syntax("unbound variable ?prop".into())
        );
    }

    #[test]
    fn logseqs_rules_need_percent_at_the_end_of_in() {
        let error = parse_map(
            r#"[:find (pull ?b [*]) :in $ % ?x :where (task ?b #{"TODO"})]"#,
            None,
            Some(r#"[[[(x ?b) [?b :block/content]]] "TODO"]"#),
        )
        .unwrap_err();
        assert!(matches!(&error.kind, QueryErrorKind::Syntax(m) if m.contains("task")));
    }

    #[test]
    fn find_names_values_once_each_in_order() {
        let source = Source::pages(&[
            ("programming", &[]),
            ("Python", &[("tags", "programming")]),
            ("Rust", &[("tags", "programming")]),
            ("Home", &[]),
        ]);
        // Logseq's guide, example 6: "All pages have a programming tag".
        let tagged = parse(
            "[:find ?name :in $ ?tag :where [?t :block/name ?tag] [?p :block/tags ?t] [?p :block/name ?name]]",
        )
        .unwrap();
        assert_eq!(
            run(&tagged, &source, &[Value::str("programming")]),
            ["python", "rust"]
        );
        // Example 5: every page's name.
        let names = parse("[:find ?tag-name :where [?tag :block/name ?tag-name]]").unwrap();
        assert_eq!(
            run(&names, &source, &[]),
            ["home", "programming", "python", "rust"]
        );
        assert_eq!(names.find_variable(), "?tag-name");
        // Two variables flatten, tuple after tuple.
        let pairs = parse(
            "[:find ?name ?tag :where [?p :block/tags ?t] [?p :block/name ?name] [?t :block/name ?tag]]",
        )
        .unwrap();
        assert_eq!(
            run(&pairs, &source, &[]),
            ["python", "programming", "rust", "programming"]
        );
    }

    #[test]
    fn aggregates_count_each_group() {
        let source = tasks();
        // Logseq's guide, example 19: the blocks of the current page.
        let count = parse(
            "[:find (count ?b) :in $ ?current-page :where [?p :block/name ?current-page] [?b :block/page ?p]]",
        )
        .unwrap();
        assert_eq!(count.block_attribute(), Some(":block/page"));
        assert_eq!(run(&count, &source, &[Value::str("dec 14th, 2026")]), ["3"]);
        let per_page = parse(
            "[:find ?name (count ?b) :where [?b :block/marker] [?b :block/page ?p] [?p :block/name ?name]]",
        )
        .unwrap();
        assert_eq!(
            run(&per_page, &source, &[]),
            ["dec 13th, 2026", "1", "dec 14th, 2026", "3", "work", "1"]
        );
        // Over no match, an aggregate gives no tuple.
        let none = parse("[:find (count ?b) :where [?b :block/marker \"WAITING\"]]").unwrap();
        assert!(run(&none, &source, &[]).is_empty());
        let latest = parse("[:find (max ?d) (min ?d) :where [?p :block/journal-day ?d]]").unwrap();
        assert_eq!(run(&latest, &source, &[]), ["20261214", "20261213"]);
        let markers =
            parse("[:find (count-distinct ?m) (count ?b) :where [?b :block/marker ?m]]").unwrap();
        assert_eq!(run(&markers, &source, &[]), ["3", "5"]);
        let days = parse("[:find (sum ?d) (avg ?d) :where [?p :block/journal-day ?d]]").unwrap();
        assert_eq!(run(&days, &source, &[]), ["40522427", "20261213.5"]);
        // `sum` of text throws. Logseq's `+` would join the text instead; lsg treats it as an error.
        let text = parse("[:find (sum ?n) :where [?p :block/name ?n]]").unwrap();
        assert!(
            text.run(&source, &[], &mut Meter::default()).is_err(),
            "sum of names throws"
        );
    }

    #[test]
    fn a_find_variable_needs_a_clause_that_binds_it() {
        let error = parse("[:find ?x :where [?p :block/name]]").unwrap_err();
        assert_eq!(
            error.kind,
            QueryErrorKind::Syntax("no clause binds ?x".into())
        );
        // An input binds a variable as a clause does.
        assert!(parse("[:find ?x :in $ ?x :where [?p :block/name ?x]]").is_ok());
    }

    #[test]
    fn a_blocks_parent_is_a_block_or_its_page() {
        let source = tasks();
        // `DOING [#B] Review` is block 1; its child `NOW Child` is block 2.
        let review = entity_value(&source, Found::Block(1));
        let children = parse(
            "[:find (pull ?b [*]) :in $ ?current-block :where [?b :block/parent ?current-block]]",
        )
        .unwrap();
        assert_eq!(children.block_attribute(), Some(":block/parent"));
        assert_eq!(run(&children, &source, &[review]), ["NOW Child"]);
        let top = parse(
            "[:find (pull ?b [*]) :where [?b :block/parent ?p] [?p :block/name \"dec 14th, 2026\"]]",
        )
        .unwrap();
        assert_eq!(run(&top, &source, &[]), ["DOING [#B] Review", "TODO Later"]);
        // The parent's own kind comes from what else reads it.
        let parents =
            parse("[:find (pull ?p [*]) :where [?b :block/marker \"NOW\"] [?b :block/parent ?p]]")
                .unwrap();
        assert_eq!(
            run(&parents, &source, &[]),
            ["Dec 13th, 2026", "Work", "DOING [#B] Review"]
        );
        let pulled = block_value(&source, 2);
        assert_eq!(
            get(
                &get(&pulled, &Value::keyword("block/parent")).unwrap(),
                &Value::keyword("db/id")
            )
            .unwrap(),
            entity_value(&source, Found::Block(1))
        );
        assert_eq!(parent_of(&source, 1), Found::Page(1));
        // A parent read first by its properties is scanned among pages and blocks.
        let projects = Source::pages(&[("Plan", &[("type", "project")])])
            .block(0, None, "Goals")
            .props(&[("type", "project")])
            .block(0, Some(0), "Ship it");
        let children = parse(
            "[:find (pull ?b [*]) :where [?p :block/properties ?pr] [(get ?pr :type) ?t] [(= ?t \"project\")] [?b :block/parent ?p]]",
        )
        .unwrap();
        assert_eq!(run(&children, &projects, &[]), ["Goals", "Ship it"]);
    }

    #[test]
    fn the_query_block_inputs_resolve_from_the_context() {
        let context = |block: Option<f64>, parent: Option<f64>| InputContext {
            today: JournalDate::new(2026, 12, 29).unwrap(),
            query_page: None,
            current_page: None,
            current_block: block.map(Value::Num),
            parent_block: parent.map(Value::Num),
            clock: Arc::new(crate::query_clock::UtcClock),
        };
        let form = read_form("[:current-block :parent-block]", 0).unwrap();
        assert_eq!(
            resolve_inputs(&form, &context(Some(7.0), Some(3.0)), None).unwrap(),
            [Value::Num(7.0), Value::Num(3.0)]
        );
        // With no block, as for a journal default query, each stays a keyword.
        assert_eq!(
            resolve_inputs(&form, &context(None, None), None).unwrap(),
            [
                Value::keyword("current-block"),
                Value::keyword("parent-block")
            ]
        );
    }
}
