use super::{Home, until};
use serde_json::{Value, json};
use std::fs;

#[test]
fn copies_have_private_links_and_preserve_relative_geometry() {
    let home = Home::new();
    home.run(&["open", "work"]);
    let state = || home.run(&["workspace", "snapshot"]);
    home.run(&["component", "run", "explorer", "--pane", "pane-1"]);
    home.run(&["component", "run", "diff", "--pane", "pane-2"]);
    home.run(&["mode", "space", "--fit"]);
    home.run(&["snapshot", "save", "review", "--panes", "pane-1,pane-2"]);
    home.fails(&["snapshot", "save", "review"]);
    home.run(&["snapshot", "export", "review", "review.json"]);
    home.run(&["snapshot", "import", "review.json", "shared"]);
    home.run(&["snapshot", "duplicate", "shared", "copy"]);
    assert_eq!(
        home.run(&["snapshot", "list"]),
        json!(["copy", "review", "shared"])
    );
    home.run(&["snapshot", "delete", "shared"]);
    let before = state();
    for name in ["review", "copy"] {
        let ids = home.run(&["snapshot", "restore", name])["panes"].clone();
        assert_eq!(ids.as_array().unwrap().len(), 2);
        let pane = |index: usize| home.run(&["pane", "inspect", ids[index].as_str().unwrap()]);
        until(|| pane(1)["component_ready"] == true);
        assert_eq!(pane(1)["source_panes"], json!([ids[0]]));
        assert_eq!(pane(1)["component"], "explorer");
        for axis in ["x", "y"] {
            let at = |p: &Value| p["space"][axis].as_f64().unwrap();
            let delta = at(&before["panes"][1]) - at(&before["panes"][0]);
            assert!((at(&pane(1)) - at(&pane(0)) - delta).abs() < 0.01);
        }
        assert_ne!(pane(0)["space"]["x"], before["panes"][0]["space"]["x"]);
    }
    assert_eq!(state()["panes"].as_array().unwrap().len(), 7);
    assert_eq!(state()["tabs"].as_array().unwrap().len(), 3);
    let path = home.0.path().join("review.json");
    let mut broken: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    broken["panes"][1]["component"]["sources"] = json!([777]);
    fs::write(&path, serde_json::to_vec(&broken).unwrap()).unwrap();
    home.fails(&["snapshot", "import", "review.json", "bad"]);
    home.fails(&["snapshot", "restore", "bad"]);
}

#[test]
fn importing_a_command_never_runs_it() {
    let home = Home::new();
    home.run(&["open", "work"]);
    home.run(&[
        "run",
        "--resume",
        "--",
        "sh",
        "-c",
        "echo launched >> starts; sleep 40",
    ]);
    let starts = home.0.path().join("starts");
    until(|| starts.exists());
    home.run(&["mode", "space"]);
    home.run(&["snapshot", "save", "server"]);
    home.run(&["snapshot", "export", "server", "app.json"]);
    home.run(&["snapshot", "import", "app.json", "new"]);
    home.run(&["mode", "multiplexer"]);
    let id = home.run(&["snapshot", "restore", "new"])["panes"][0]
        .as_str()
        .unwrap()
        .to_owned();
    until(|| {
        home.run(&["capture", "-b", &id])["text"]
            .as_str()
            .unwrap()
            .contains("Run again?")
    });
    assert_eq!(fs::read_to_string(starts).unwrap(), "launched\n");
}
