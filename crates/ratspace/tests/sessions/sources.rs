use super::{Home, UnixStream, fs, json, request, until};
use std::os::unix::fs::PermissionsExt;

// The test executable doubles as a real third-party component process so the
// host can check SO_PEERCRED without exposing a test-only API.
#[test]
fn probe() {
    let Ok(result) = std::env::var("RATSPACE_TEST_RESULT") else {
        return;
    };
    let inspect = || -> std::io::Result<String> {
        let input = ratspace_component::workspace::inputs()?.remove(0);
        let status = input.git().status()?;
        let file = input.read_file("only-here")?;
        assert!(!status.truncated && !file.truncated);
        assert!(
            status
                .changes
                .iter()
                .any(|c| c.path.to_str() == Some("only-here"))
        );
        assert!(input.read_file("../outside").is_err());
        Ok(String::from_utf8(file.bytes).unwrap())
    };
    fs::write(result, inspect().unwrap_or_else(|e| e.to_string())).unwrap();
}

#[test]
fn same_sdk_reads_local_and_imported_inputs_with_owner_permission() {
    let home = Home::new();
    let dir = home.0.path();
    let config = dir.join("ratspace/ratspace.toml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    home.run(&["session", "create", "work"]);
    let info = home.run(&["session", "create", "desk"]);
    let local = |args: &[&str]| home.run(&[&["-s", "desk"][..], args].concat());
    for name in ["work", "desk"] {
        home.run(&[
            "-s",
            name,
            "send",
            "-b",
            "pane-1",
            "--submit",
            &format!("mkdir {name} && cd {name} && git init -q && printf {name} >only-here"),
        ]);
        until(|| dir.join(name).join("only-here").is_file());
    }
    local(&["workspace", "import", "local:work", "--pane", "pane-1"]);
    let probe = |name: &str, pane: &str| {
        let script = dir.join(format!("probe-{name}"));
        let output = dir.join(name);
        fs::write(&script, format!("#!/bin/sh\nexport RATSPACE_TEST_RESULT='{}'\nexec '{}' --exact sources::probe 3>&1 >\"$RATSPACE_TEST_RESULT.log\" 2>&1\n", output.display(), std::env::current_exe().unwrap().display())).unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
        let socket = UnixStream::connect(info["socket"].as_str().unwrap()).unwrap();
        request(
            socket,
            "component.open",
            &json!({"component":script, "id":pane}),
        )
        .unwrap();
        until(|| fs::metadata(&output).is_ok_and(|m| m.len() > 0));
        fs::read_to_string(output).unwrap()
    };
    assert_eq!(probe("local-result", "pane-1"), "desk");
    let denied = probe("denied-result", "pane-2");
    assert!(denied.contains("remote_reads"), "{denied}");
    fs::write(
        &config,
        "[components]\nremote_reads = [\"git-status\", \"read-file\"]\n",
    )
    .unwrap();
    home.run(&["-s", "work", "reload"]);
    assert_eq!(probe("remote-result", "pane-2"), "work");
}

#[test]
fn remote_launch_requires_a_host_approved_registration_and_never_sends_a_path() {
    let home = Home::new();
    let dir = home.0.path();
    home.run(&["session", "create", "work"]);
    home.run(&["session", "create", "desk"]);
    let local = |args: &[&str]| home.run(&[&["-s", "desk"][..], args].concat());
    let host = |args: &[&str]| home.run(&[&["-s", "work"][..], args].concat());
    host(&[
        "send",
        "-b",
        "pane-1",
        "--submit",
        "mkdir repo && cd repo && touch ready",
    ]);
    until(|| dir.join("repo/ready").is_file());
    local(&["workspace", "import", "local:work", "--pane", "pane-1"]);
    let script = dir.join("report");
    fs::write(
        &script,
        "#!/bin/sh\npwd > where\nexec \"$RATSPACE_BIN\" builtin processes\n",
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
    let config = dir.join("ratspace/ratspace.toml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    let register = |placement: &str| {
        fs::write(
            &config,
            format!(
                "[components.registered.report]\nexecutable = '{}'\nplacement = '{placement}'\n",
                script.display()
            ),
        )
        .unwrap();
        host(&["reload"]);
    };
    let args = ["component", "run", "@report", "--pane", "pane-2"];
    register("local");
    home.fails(&[&["-s", "desk"][..], &args].concat());
    assert!(!dir.join("repo/where").exists());
    register("source");
    let opened = local(&args);
    assert_eq!(opened["remote"], "local:work");
    assert_eq!(opened["component"], "@report");
    assert_eq!(opened["ready"], true);
    assert_eq!(
        fs::read_to_string(dir.join("repo/where")).unwrap().trim(),
        dir.join("repo").to_str().unwrap()
    );
    assert!(
        host(&["component", "list"])
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["name"] == "@report")
    );
    assert_eq!(local(&args)["id"], opened["id"]);
}
