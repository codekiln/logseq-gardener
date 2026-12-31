//! One module per feature area. Each handler is registered in [`crate::dispatch`].

pub(crate) mod cards;
pub(crate) mod code_actions;
pub(crate) mod code_lens;
pub(crate) mod commands;
pub(crate) mod completion;
pub(crate) mod definition;
pub(crate) mod diagnostics;
pub(crate) mod embeds;
pub(crate) mod folding;
pub(crate) mod formatting;
pub(crate) mod highlights;
pub(crate) mod hover;
pub(crate) mod indent_blocks;
pub(crate) mod inlay_hints;
pub(crate) mod links;
pub(crate) mod live;
pub(crate) mod plugins;
pub(crate) mod queries;
pub(crate) mod references;
pub(crate) mod rename;
pub(crate) mod status;
pub(crate) mod symbols;
pub(crate) mod sync;
pub(crate) mod tokens;
pub(crate) mod watch;
