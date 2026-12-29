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

use crate::journals::JournalDate;
use crate::query::{QueryError, QueryErrorKind};
use crate::query_form::{Form, FormKind};
use crate::query_page::{Row, typed_properties};
use crate::query_script::{Builtin, Meter, Thrown, Value, call_builtin, equal, get};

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
}

/// What an entity variable names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A plain value, or a variable no pattern uses as an entity.
    Value,
    Page,
    Block,
    /// Both a page and a block, which no entity is.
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
            _ => return None,
        })
    }

    /// The kind of entity that has the attribute; `None` for one both kinds have.
    fn subject(self) -> Option<Kind> {
        match self {
            Self::Name | Self::OriginalName | Self::Journal | Self::JournalDay => Some(Kind::Page),
            Self::Properties => None,
            _ => Some(Kind::Block),
        }
    }

    /// Whether the attribute's value is a page.
    fn names_page(self) -> bool {
        matches!(self, Self::Page | Self::Refs | Self::PathRefs)
    }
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

#[derive(Clone, Debug, PartialEq)]
enum Clause {
    Data {
        subject: usize,
        attribute: Attribute,
        target: Target,
    },
    /// `[(get a b) ?out]`, with an optional default as the third argument.
    Bind(Vec<Operand>, usize),
    /// `[(contains? a b)]`, `[(= a b)]`, `[(< a b)]` and the like.
    Predicate(Builtin, Vec<Operand>),
}

/// A query in the subset, ready to run.
#[derive(Clone, Debug, PartialEq)]
pub struct DatalogQuery {
    clauses: Vec<Clause>,
    variables: Vec<String>,
    kinds: Vec<Kind>,
    /// The slot `:find (pull ?x [*])` pulls.
    find: usize,
    /// The slots `:in $ ?a …` names, in order.
    inputs: Vec<usize>,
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

    fn operand(&self, form: &Form) -> Result<Operand, QueryError> {
        if let Some(name) = is_variable(form) {
            return match self.slot(name) {
                Some(slot) if self.bound[slot] => Ok(Operand::Var(slot)),
                _ => Err(syntax(format!("unbound variable {name}"), form.offset)),
            };
        }
        literal(form).map(Operand::Lit)
    }
}

/// Read a `:query` vector in the subset. An unbound variable is a syntax error; any other
/// form outside the subset is an unsupported-form error with the form's byte offset.
pub fn parse_datalog(form: &Form) -> Result<DatalogQuery, QueryError> {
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
    // `:find (pull ?x [*])`
    let Some(pull) = items.get(position) else {
        return Err(syntax(":find needs (pull ?x [*])", form.offset));
    };
    position += 1;
    let pulled = match &pull.kind {
        FormKind::List(parts)
            if parts.len() == 3
                && matches!(&parts[0].kind, FormKind::Symbol(s) if s == "pull")
                && matches!(&parts[2].kind, FormKind::Vector(w) if w.len() == 1 && matches!(&w[0].kind, FormKind::Symbol(s) if s == "*")) =>
        {
            is_variable(&parts[1]).map(|name| (name, parts[1].offset))
        }
        _ => None,
    };
    let Some((find_variable, find_offset)) = pulled else {
        return Err(unsupported(pull.name(), pull.offset));
    };
    let mut reading = Reading {
        variables: vec![find_variable.to_owned()],
        bound: vec![false],
    };
    // `:in $ ?a …`
    let mut inputs = Vec::new();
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
            let Some(name) = is_variable(input) else {
                return Err(unsupported(input.name(), input.offset));
            };
            if reading.slot(name).is_some_and(|slot| reading.bound[slot]) {
                return Err(syntax(format!("{name} is already bound"), input.offset));
            }
            let slot = reading.slot_or_new(name);
            reading.bound[slot] = true;
            inputs.push(slot);
            position += 1;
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
    let mut clauses = Vec::new();
    let mut block_attribute = None;
    for clause in &items[position..] {
        clauses.push(parse_clause(clause, &mut reading, &mut block_attribute)?);
    }
    let kinds = infer_kinds(&clauses, reading.variables.len());
    if kinds[0] == Kind::Value {
        return Err(syntax(
            format!("no data pattern binds {find_variable}"),
            find_offset,
        ));
    }
    Ok(DatalogQuery {
        clauses,
        variables: reading.variables,
        kinds,
        find: 0,
        inputs,
        block_attribute,
    })
}

fn parse_clause(
    clause: &Form,
    reading: &mut Reading,
    block_attribute: &mut Option<String>,
) -> Result<Clause, QueryError> {
    let FormKind::Vector(parts) = &clause.kind else {
        // `(or …)`, `(not …)`, `(and …)` and rule calls.
        return Err(match &clause.kind {
            FormKind::List(parts) => match parts.first() {
                Some(head) => unsupported(head.name(), head.offset),
                None => unsupported(clause.name(), clause.offset),
            },
            _ => unsupported(clause.name(), clause.offset),
        });
    };
    let Some(head) = parts.first() else {
        return Err(unsupported(clause.name(), clause.offset));
    };
    if let FormKind::List(call) = &head.kind {
        return parse_function(call, head, &parts[1..], reading);
    }
    // A data pattern: `[?e :attribute]` or `[?e :attribute v]`.
    let Some(subject) = is_variable(head) else {
        return Err(unsupported(head.name(), head.offset));
    };
    let Some(attribute_form) = parts.get(1) else {
        return Err(syntax("a data pattern needs an attribute", clause.offset));
    };
    let attribute = match &attribute_form.kind {
        FormKind::Keyword(k) => Attribute::read(k),
        _ => None,
    }
    .ok_or_else(|| unsupported(attribute_form.name(), attribute_form.offset))?;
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
        "get" if !rest.is_empty() => {
            if !(2..=3).contains(&arguments.len()) {
                return Err(syntax("get takes two or three arguments", head.offset));
            }
            let operands = operands()?;
            let [output] = rest else {
                return Err(unsupported(rest[1].name(), rest[1].offset));
            };
            let Some(variable) = is_variable(output) else {
                return Err(unsupported(output.name(), output.offset));
            };
            if reading.slot(variable).is_some() {
                return Err(syntax(
                    format!("{variable} is already bound"),
                    output.offset,
                ));
            }
            let slot = reading.slot_or_new(variable);
            reading.bound[slot] = true;
            Ok(Clause::Bind(operands, slot))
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
/// `:block/properties` names is a page, as a page query reads it.
fn infer_kinds(clauses: &[Clause], slots: usize) -> Vec<Kind> {
    let mut kinds = vec![Kind::Value; slots];
    let mut entity = vec![false; slots];
    let mark = |kinds: &mut Vec<Kind>, slot: usize, kind: Kind| {
        kinds[slot] = match kinds[slot] {
            Kind::Value => kind,
            same if same == kind => same,
            _ => Kind::Conflict,
        };
    };
    for clause in clauses {
        if let Clause::Data {
            subject,
            attribute,
            target,
        } = clause
        {
            entity[*subject] = true;
            if let Some(kind) = attribute.subject() {
                mark(&mut kinds, *subject, kind);
            }
            if let (true, Target::Var(slot)) = (attribute.names_page(), target) {
                entity[*slot] = true;
                mark(&mut kinds, *slot, Kind::Page);
            }
        }
    }
    for (kind, entity) in kinds.iter_mut().zip(entity) {
        if entity && *kind == Kind::Value {
            *kind = Kind::Page;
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
    ];
    if let Some(marker) = source.block_marker(block) {
        pairs.push((Value::keyword("block/marker"), Value::str(marker)));
    }
    if let Some(priority) = source.block_priority(block) {
        pairs.push((Value::keyword("block/priority"), Value::str(priority)));
    }
    let properties = source.block_properties(block);
    if !properties.is_empty() {
        pairs.push((
            Value::keyword("block/properties"),
            typed_properties(&properties),
        ));
    }
    Value::Map(Rc::new(pairs))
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
        _ => Vec::new(),
    }
}

type Tuple = Vec<Option<Value>>;

impl DatalogQuery {
    /// The pulled variable's name, for messages.
    pub fn find_variable(&self) -> &str {
        &self.variables[self.find]
    }

    /// How many inputs `:in` names after `$`.
    pub fn input_count(&self) -> usize {
        self.inputs.len()
    }

    /// The first block attribute the query reads, as written, when any variable is a block.
    pub fn block_attribute(&self) -> Option<&str> {
        self.kinds
            .iter()
            .any(|kind| matches!(kind, Kind::Block | Kind::Conflict))
            .then_some(self.block_attribute.as_deref())
            .flatten()
    }

    /// Run over `source` with `inputs` bound to the `:in` variables, charging one step per
    /// binding each clause reads and per entity a scan looks at. Returns each page and
    /// block the pulled variable names, once each, pages first, each kind in source order.
    pub fn run(
        &self,
        source: &dyn DatalogSource,
        inputs: &[Value],
        meter: &mut Meter,
    ) -> Result<Vec<Found>, Thrown> {
        if inputs.len() != self.inputs.len() {
            return Err(Thrown::Error(format!(
                "the query's :in names {} inputs and :inputs gives {}",
                self.inputs.len(),
                inputs.len()
            )));
        }
        if self.kinds.contains(&Kind::Conflict) {
            return Ok(Vec::new());
        }
        let mut start: Tuple = vec![None; self.variables.len()];
        for (slot, value) in self.inputs.iter().zip(inputs) {
            start[*slot] = Some(value.clone());
        }
        let mut tuples = vec![start];
        for clause in &self.clauses {
            tuples = self.step(clause, tuples, source, meter)?;
            if tuples.is_empty() {
                break;
            }
        }
        let found: BTreeSet<usize> = tuples
            .iter()
            .filter_map(|tuple| match &tuple[self.find] {
                Some(Value::Num(n)) => Some(*n as usize),
                _ => None,
            })
            .collect();
        Ok(found
            .into_iter()
            .filter_map(|n| entity_of(source, &Value::Num(n as f64)))
            .collect())
    }

    fn value(operand: &Operand, tuple: &Tuple) -> Value {
        match operand {
            Operand::Var(slot) => tuple[*slot].clone().unwrap_or(Value::Nil),
            Operand::Lit(value) => value.clone(),
        }
    }

    /// The entities of a slot's kind, as the found type.
    fn entities(&self, source: &dyn DatalogSource, slot: usize) -> Vec<Found> {
        match self.kinds[slot] {
            Kind::Block => (0..source.block_count()).map(Found::Block).collect(),
            _ => (0..source.page_count()).map(Found::Page).collect(),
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
                        self.entities(source, *subject)
                            .into_iter()
                            .filter_map(|entity| {
                                let found = values(source, entity, *attribute);
                                (!found.is_empty()).then(|| (entity_number(source, entity), found))
                            })
                            .collect()
                    });
                    meter.charge(entries.len() as u64)?;
                    let bound_page = match target {
                        Target::Var(slot) if attribute.names_page() => match &tuple[*slot] {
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
            Clause::Bind(operands, output) => {
                for mut tuple in tuples {
                    meter.charge(1)?;
                    let arguments: Vec<Value> = operands
                        .iter()
                        .map(|operand| Self::value(operand, &tuple))
                        .collect();
                    let found = if arguments.len() == 2 {
                        get(&arguments[0], &arguments[1])?
                    } else {
                        call_builtin(Builtin::Get, &arguments, meter)?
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
                    if call_builtin(*builtin, &arguments, meter)?.truthy() {
                        out.push(tuple);
                    }
                }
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
}

/// Resolve the `:inputs` vector as Logseq 0.10.15's `resolve-input` does
/// (<https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L75-L160>).
/// An input Logseq resolves to a time in milliseconds, or to the query's block, is an
/// unsupported-form error naming it.
pub fn resolve_inputs(form: &Form, context: &InputContext) -> Result<Vec<Value>, QueryError> {
    let FormKind::Vector(items) = &form.kind else {
        return Err(unsupported(form.name(), form.offset));
    };
    items
        .iter()
        .map(|item| match &item.kind {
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

/// A keyword input's value; `None` for one `lsg` can't resolve yet.
fn resolve_keyword(name: &str, context: &InputContext) -> Option<Value> {
    let today = context.today;
    let day = |offset: i64| {
        Value::Num(journal_day_number(JournalDate::from_unix_days(
            today.unix_days() + offset,
        )))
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
        "current-block" | "parent-block" | "right-now-ms" | "start-of-today-ms"
        | "end-of-today-ms" => return None,
        _ => {}
    }
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let time = |text: &str| {
        matches!(text, "ms" | "start" | "end")
            || (digits(text) && matches!(text.len(), 2 | 4 | 6 | 9))
    };
    // `:today-start`, `:today-1200` and the like are times in milliseconds.
    if name
        .strip_prefix("today-")
        .is_some_and(|rest| rest != "ms" && time(rest))
    {
        return None;
    }
    // `:+7d`, `:-2w`, `:+1m`, `:-1y`; `:+7d-start`, `:-1w-1200` and the like are times in
    // milliseconds.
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
                    return amount.parse::<i64>().ok().map(|amount| {
                        Value::Num(journal_day_number(offset_date(today, sign * amount, unit)))
                    });
                }
                // Logseq reads `:+7` and `:+7d-` as dates but can't resolve them.
                (None, _) => return None,
                (Some(unit), after) if "dwmy".contains(unit) => {
                    if let Some(time_part) = after.strip_prefix('-')
                        && (time_part.is_empty() || time(time_part))
                    {
                        return None;
                    }
                }
                _ => {}
            }
        }
    }
    // The older `:7d`, `:7d-before` and `:7d-after`; `:7d-before-ms` and `:7d-after-ms` are
    // times in milliseconds.
    if let Some(count) = name
        .strip_suffix("d-before-ms")
        .or_else(|| name.strip_suffix("d-after-ms"))
        && digits(count)
    {
        return None;
    }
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
        return count
            .parse::<i64>()
            .ok()
            .map(|amount| day(if after { amount } else { -amount }));
    }
    // Logseq hands back a keyword it does not resolve.
    Some(Value::keyword(name))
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
            });
            self
        }

        fn refs(mut self, refs: Vec<usize>) -> Self {
            self.blocks.last_mut().unwrap().refs = refs;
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
    }

    fn run(query: &DatalogQuery, source: &Source, inputs: &[Value]) -> Vec<String> {
        query
            .run(source, inputs, &mut Meter::default())
            .unwrap()
            .into_iter()
            .map(|found| match found {
                Found::Page(page) => source.rows[page].original_name.to_string(),
                Found::Block(block) => source.blocks[block].text.to_owned(),
            })
            .collect()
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
            ("[:find (pull ?p [*]) :in $ % :where [?p :block/name]]", "%"),
            ("[:find (pull ?p [*]) :where (or [?p :block/name])]", "or"),
            ("[:find (pull ?p [*]) :where (not [?p :block/name])]", "not"),
            ("[:find ?p :where [?p :block/name]]", "?p"),
            (
                "[:find (pull ?p [:block/name]) :where [?p :block/name]]",
                "(",
            ),
            ("[:find (count ?p) :where [?p :block/name]]", "("),
            (
                "[:find (pull ?p [*]) :where [?p :block/name ?n] [(str ?n) ?s]]",
                "str",
            ),
            (
                "[:find (pull ?p [*]) :where [?p :block/name ?n] [(re-find ?n \"x\")]]",
                "re-find",
            ),
            (
                "[:find (pull ?p [*]) :where [?p :block/parent]]",
                ":block/parent",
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
        assert_eq!(found, [Found::Page(0), Found::Page(1), Found::Page(2)]);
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
            },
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
        for input in [
            ":right-now-ms",
            ":start-of-today-ms",
            ":today-start",
            ":-1d-ms",
            ":+1w-start",
            ":7d-before-ms",
            ":today-1200",
            ":-1w-123456789",
            ":current-block",
        ] {
            assert_eq!(
                inputs(&format!("[{input}]")).unwrap_err().kind,
                QueryErrorKind::Unsupported(input.to_owned()),
                "{input}"
            );
        }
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
}
