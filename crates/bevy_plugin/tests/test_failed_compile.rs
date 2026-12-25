use bevy::prelude::*;
use bevy_yarnspinner::prelude::*;
use utils::prelude::*;

mod utils;

#[derive(Resource, Default)]
struct Failed(Vec<String>);

/// A file that parses and does not compile, a variable in it a number and then a word, as the app
/// first loads its yarn: said once, with the file and the line, and the app goes on with no project.
#[test]
fn yarn_that_does_not_compile_at_first_load_is_said_once() {
    let mut app = App::new();
    let source = "title: Start\n---\n<<set $kind = 1>>\n<<set $kind = \"one\">>\n===\n";
    app.setup_default_plugins()
        .add_plugins(YarnSpinnerPlugin::with_yarn_source(
            YarnFileSource::InMemory(YarnFile::new("kinds.yarn", source).unwrap()),
        ))
        .init_resource::<Failed>()
        .add_systems(
            Last,
            |mut failures: MessageReader<YarnCompileFailed>, mut failed: ResMut<Failed>| {
                failed.0.extend(failures.read().map(|f| f.error.clone()));
            },
        );
    for _ in 0..20 {
        app.update();
    }
    let failed = &app.world().resource::<Failed>().0;
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert!(failed[0].contains("kinds.yarn:4:"), "{}", failed[0]);
    assert!(app.world().get_resource::<YarnProject>().is_none());
}

/// Text made in memory and cut off inside a command is an error with its file and line, and a file
/// given such text keeps what it had.
#[test]
fn text_in_memory_that_does_not_parse_is_an_error() {
    let cut_off = "title: Start\n---\nA line.\n<<if";
    let said = YarnFile::new("cut.yarn", cut_off).unwrap_err().to_string();
    assert!(said.contains("cut.yarn:4:"), "{said}");

    let whole = "title: Start\n---\nA line.\n===\n";
    let mut file = YarnFile::new("cut.yarn", whole).unwrap();
    let said = file.set_content(cut_off.into()).unwrap_err().to_string();
    assert!(said.contains("cut.yarn:4:"), "{said}");
    assert_eq!(file.content(), whole);
}
