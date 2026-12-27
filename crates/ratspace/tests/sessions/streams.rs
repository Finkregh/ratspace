use super::Home;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratspace_client::{Change, Client, local};
use std::{path::Path, time::Duration};

fn connect(info: &serde_json::Value) -> Client {
    let mut c =
        Client::connect(local(Path::new(info["socket"].as_str().unwrap())).unwrap()).unwrap();
    c.socket()
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let Change::Workspace(w) = c.receive().unwrap() else {
        panic!("missing workspace")
    };
    assert_eq!(w.session, "streams");
    assert_eq!(w.tabs[0].panes, [1]);
    assert!(!w.generation.is_empty());
    c.sender.subscribe(vec![1], 120, 60).unwrap();
    c
}

fn next(c: &mut Client, b: &mut Option<ratatui::buffer::Buffer>) {
    loop {
        if let Change::Grid(1, update) = c.receive().unwrap() {
            update.apply(b).unwrap();
            return;
        }
    }
}

#[test]
fn stalled_viewer_does_not_block_input_or_other_subscribers() {
    let home = Home::new();
    let info = home.run(&["session", "create", "streams", "--size", "1280x720"]);
    let mut first = connect(&info);
    let mut second = connect(&info);
    let (mut a, mut b) = (None, None);
    next(&mut first, &mut a);
    next(&mut second, &mut b);
    second.sender.ack(1).unwrap();
    for (client, ch) in [(first.sender.clone(), 'x'), (second.sender.clone(), 'y')] {
        client
            .input(
                1,
                &Event::Key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE)),
            )
            .unwrap();
        loop {
            next(&mut second, &mut b);
            second.sender.ack(1).unwrap();
            if b.as_ref()
                .unwrap()
                .content
                .iter()
                .any(|cell| cell.symbol() == ch.to_string())
            {
                break;
            }
        }
    }
    first.sender.ack(1).unwrap();
    next(&mut first, &mut a);
    assert_eq!(a, b);
    drop(first);
    drop(second);
    home.run(&["session", "stop", "streams"]);
}

#[test]
fn graphical_preview_is_downsampled_and_accepts_input() {
    let home = Home::new();
    let info = home.run(&["session", "create", "streams", "--size", "1280x720"]);
    let mut viewer = connect(&info);
    let mut grid = None;
    next(&mut viewer, &mut grid);
    viewer.sender.ack(1).unwrap();
    let socket =
        std::os::unix::net::UnixStream::connect(info["wayland_display"].as_str().unwrap()).unwrap();
    let keys = super::client::exercise_with_buffer(socket, (320, 160), |roundtrip| {
        loop {
            if let Change::Grid(1, update) = viewer.receive().unwrap() {
                viewer.sender.ack(1).unwrap();
                if let Some(Some(image)) = update.image {
                    assert!(image.width <= 120 && image.height <= 60);
                    break;
                }
            }
        }
        viewer
            .sender
            .input(
                1,
                &Event::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
            )
            .unwrap();
        std::thread::sleep(Duration::from_millis(80));
        roundtrip();
        viewer.sender.close(1).unwrap();
    });
    assert!(keys.windows(2).any(|p| p == [45, 45]), "{keys:?}");
    home.run(&["session", "stop", "streams"]);
}
