//! One voice for absence on every surface that has nothing to show.
//!
//! A dead end is a decision failure: the reader cannot tell whether the catalogue is empty,
//! the query was too narrow, or the selection never happened. These constants name the
//! difference, and `empty_state` gives every recovery link the same 44px target.

use crate::html::Html;

pub const NO_PROJECTS_SELECTED: &str =
    "No projects selected. Add a slug in the form above to begin.";
pub const NO_COMPARISON: &str =
    "Nothing to compare yet. Add at least one readable project slug.";
pub const NO_SEARCH_HITS: &str = "No project matches";
pub const EMPTY_CATALOGUE: &str =
    "No projects are visible yet. This is an empty catalogue, not a failed search.";
pub const NO_LISTS: &str =
    "No lists are visible yet. Open a project and use its Lists tab to create one.";

/// A message and its real links, with no invented counts or results.
pub fn empty_state(out: &mut Html, message: &str, actions: &[(&str, &str)]) {
    out.open("p", &[("class", "muted")]).text(message).close("p");
    if actions.is_empty() {
        return;
    }
    out.open("div", &[("class", "empty-state-actions")]);
    for (href, label) in actions {
        out.open("a", &[("href", href)]).text(label).close("a");
    }
    out.close("div");
}
