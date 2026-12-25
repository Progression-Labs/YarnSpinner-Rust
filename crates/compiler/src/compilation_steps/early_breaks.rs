use crate::listeners::DiagnosticVec;
use crate::prelude::*;

/// A file that does not parse goes no further: every later step takes a whole tree for granted, and
/// one cut off inside a command has rules with no context of their own, which a visitor panics on.
pub(crate) fn break_on_syntax_errors(
    mut state: CompilationIntermediate,
) -> CompilationIntermediate {
    state.early_break = state.diagnostics.has_errors();
    state
}

pub(crate) fn break_on_job_with_only_strings(
    mut state: CompilationIntermediate,
) -> CompilationIntermediate {
    if state.job.compilation_type == CompilationType::StringsOnly {
        state.result = Some(Ok(Compilation {
            string_table: state.string_table.clone().into(),
            contains_implicit_string_tags: state.string_table.contains_implicit_string_tags(),
            warnings: state.diagnostics.clone(),
            ..Default::default()
        }));
        state.early_break = true;
    }
    state
}

pub(crate) fn break_on_job_with_only_declarations(
    mut state: CompilationIntermediate,
) -> CompilationIntermediate {
    if state.job.compilation_type == CompilationType::DeclarationsOnly {
        state.result = Some(Ok(Compilation {
            declarations: state.derived_variable_declarations.clone(),
            warnings: state.diagnostics.clone(),
            file_tags: state.file_tags.clone(),
            ..Default::default()
        }));
        state.early_break = true;
    }
    state
}
