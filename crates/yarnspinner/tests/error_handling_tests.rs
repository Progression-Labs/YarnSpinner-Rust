//! Adapted from <https://github.com/YarnSpinnerTool/YarnSpinner/blob/da39c7195107d8211f21c263e4084f773b84eaff/YarnSpinner.Tests/ErrorHandlingTests.cs>

use crate::test_base::*;
use test_base::prelude::*;
use yarnspinner::compiler::*;

mod test_base;

#[test]
fn test_malformed_if_statement() {
    let result = Compiler::from_test_source("<<if true>> // error: no endif")
        .compile()
        .unwrap_err();

    println!("{result}");
    assert!(result.0.iter().any(|d| {
        d.message
            .contains("Expected an <<endif>> to match the <<if>> statement on line 3")
    }));
}

#[test]
fn test_extraneous_else() {
    let result = Compiler::from_test_source(
        "<<if true>>\n\
            One\n\
            <<else>>\n\
            Two\n\
            <<else>> // error: more than one else\n\
            Three\n\
            <<endif>>",
    )
    .compile()
    .unwrap_err();

    println!("{result}");
    assert!(result.0.iter().any(|d| {
        d.message
            .contains("More than one <<else>> statement in an <<if>> statement isn't allowed")
    }));
    assert!(result.0.iter().any(|d| {
        d.message
            .contains("Unexpected \"endif\" while reading a statement")
    }));
}

#[test]
fn test_empty_command() {
    let result = Compiler::from_test_source("\n<<>>\n")
        .compile()
        .unwrap_err();
    println!("{result}");

    assert!(
        result
            .0
            .iter()
            .any(|d| d.message.contains("Command text expected"))
    );
}

#[test]
fn test_invalid_variable_name_in_set_or_declare() {
    let result = Compiler::from_test_source("\n<<set test = 1>>\n")
        .compile()
        .unwrap_err();

    println!("{result}");
    assert!(
        result
            .0
            .iter()
            .any(|d| d.message == "Variable names need to start with a $")
    );

    let result = Compiler::from_test_source("\n<<declare test = 1>>\n")
        .compile()
        .unwrap_err();

    println!("{result}");
    assert!(
        result
            .0
            .iter()
            .any(|d| d.message == "Variable names need to start with a $")
    );
}

#[test]
fn test_invalid_function_call() {
    let result = Compiler::from_test_source("<<if someFunction(>><<endif>>")
        .compile()
        .unwrap_err();

    println!("{result}");
    assert!(result.0.iter().any(|d| {
        d.message
            .contains("Unexpected \">>\" while reading a function call")
    }));
}

#[test]
fn test_compiling_same_file_twice_fails() {
    let result = Compiler::new()
        .read_file(space_demo_scripts_path().join("Sally.yarn"))
        .read_file(space_demo_scripts_path().join("Sally.yarn"))
        .extend_library(TestBase::new().dialogue.library().clone())
        .compile();
    let diagnostics = result.unwrap_err().0;
    assert!(
        diagnostics
            .iter()
            .any(|d| d.message.contains("Duplicate line ID line:794945"))
    );
}

#[test]
fn test_empty_nodes_generate_warnings() {
    let result = Compiler::from_test_source("").compile().unwrap();

    let warnings = result
        .warnings
        .iter()
        .filter(|d| matches!(d.severity, DiagnosticSeverity::Warning))
        .collect::<Vec<_>>();

    assert_eq!(warnings.len(), 1);
    assert_eq!(
        warnings.first().unwrap().message,
        "Node \"Start\" is empty and will not be included in the compiled output."
    );
}

/// Every yarn file of the test data, cut off at every byte, as a file saved by halves is.
/// What is left either still is a yarn file, its last node closed, or is an error that names the
/// file and a line of it. It never panics, compiled whole or for its strings alone, nor when shown.
#[test]
fn a_file_cut_off_anywhere_is_an_error_naming_file_and_line() {
    let dir = std::env::temp_dir().join(format!("yarn-cut-off-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cut_file = dir.join("cut.yarn");
    let library = TestBase::new().dialogue.library().clone();
    let mut wrong = vec![];
    let mut cuts = 0;
    for path in [
        test_data_path().join("TestCases"),
        space_demo_scripts_path(),
    ]
    .iter()
    .flat_map(|dir| std::fs::read_dir(dir).unwrap())
    .map(|entry| entry.unwrap().path())
    .filter(|path| path.extension().is_some_and(|it| it == "yarn"))
    {
        let bytes = std::fs::read(&path).unwrap();
        for cut in 0..bytes.len() {
            cuts += 1;
            let left = &bytes[..cut];
            std::fs::write(&cut_file, left).unwrap();
            // Whether what is left ends between two nodes, or in the line that closes one.
            let last_line = left
                .split(|b| *b == b'\n')
                .rfind(|line| !line.trim_ascii().is_empty());
            let closed = last_line.is_some_and(|line| line.trim_ascii().starts_with(b"==="));
            let lines = left.split(|b| *b == b'\n').count();
            for compilation_type in [
                CompilationType::FullCompilation,
                CompilationType::StringsOnly,
            ] {
                let said = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let mut compiler = Compiler::new();
                    compiler
                        .extend_library(library.clone())
                        .with_compilation_type(compilation_type.clone());
                    let compiled = match compiler.try_read_file(&cut_file) {
                        Ok(compiler) => compiler.compile().map(|_| ()),
                        Err(e) => Err(e.downcast::<CompilerError>().unwrap()),
                    };
                    compiled.map_err(|e| {
                        let line = e.0.iter().find_map(|d| d.range.as_ref());
                        (e.to_string(), line.map(|range| range.start.line + 1))
                    })
                }));
                let fault = match said {
                    Err(_) => "panics".to_owned(),
                    Ok(Ok(())) if !closed => "compiles".to_owned(),
                    Ok(Ok(())) => continue,
                    Ok(Err((said, Some(line))))
                        if said.contains(&format!("cut.yarn:{line}:")) && line <= lines =>
                    {
                        continue;
                    }
                    Ok(Err((said, line))) => format!("says line {line:?} of {lines}: {said}"),
                };
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                wrong.push(format!(
                    "{name} cut at {cut}, {compilation_type:?}: {fault}"
                ));
            }
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        cuts > 15_000,
        "only {cuts} cuts: is the submodule checked out?"
    );
    let shown = wrong.len().min(40);
    assert!(
        wrong.is_empty(),
        "{} of {cuts} cuts, twice each:\n{}",
        wrong.len(),
        wrong[..shown].join("\n")
    );
}

/// A character no command can hold is said to be on its own line, however far down the file.
#[test]
fn a_character_that_cannot_be_read_is_reported_on_its_line() {
    let lines = "A line of talk.\n".repeat(36);
    let source = format!("{lines}<<set $gold = 1 ` 2>>\nAnother.");
    let result = Compiler::from_test_source(&source).compile().unwrap_err();
    println!("{result}");
    let unread: Vec<_> = (result.0.iter())
        .filter(|d| d.message.contains("token recognition error"))
        .collect();
    assert_eq!(unread.len(), 1, "{result}");
    assert_eq!(unread[0].range.as_ref().unwrap().start.line + 1, 39);
    let shown = unread[0].to_string();
    assert!(shown.contains(":39:"), "{shown}");
    assert!(shown.contains("<<set $gold = 1 ` 2>>"), "{shown}");
}
