//! The kept drafts through the commands: what a quit right after typing must not lose.

use serde_json::{Value, json};

use crate::test_support::TestApp;

fn read(app: &TestApp) -> Value {
    app.invoke("drafts_read", json!({})).unwrap()
}

fn keep(app: &TestApp, key: &str, draft: Option<&str>) {
    app.invoke::<Value>("draft_keep", json!({ "key": key, "draft": draft }))
        .unwrap();
}

#[test]
fn a_kept_draft_is_read_back_and_a_dropped_one_is_not() {
    let app = TestApp::new();
    assert_eq!(read(&app), Value::Null, "nothing was ever kept");
    keep(&app, "todo.draft.a", Some("one"));
    keep(&app, "todo.draft.b", Some("two"));
    keep(&app, "todo.draft.a", Some("one, more"));
    keep(&app, "todo.draft.b", None);
    assert_eq!(read(&app), json!({ "todo.draft.a": "one, more" }));
    keep(&app, "todo.draft.a", None);
    assert_eq!(
        read(&app),
        json!({}),
        "kept nothing is not the same as never kept"
    );
}

#[test]
fn dropping_what_was_never_kept_makes_no_file() {
    let app = TestApp::new();
    keep(&app, "todo.draft.a", None);
    assert_eq!(read(&app), Value::Null);
}
