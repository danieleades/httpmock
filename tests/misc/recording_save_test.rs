use httpmock::prelude::*;
use reqwest::blocking::Client;

#[test]
fn saving_the_same_scenario_twice_keeps_both_files() {
    let target_server = MockServer::start();
    target_server.mock(|when, then| {
        when.any_request();
        then.status(200).body("hi");
    });

    let recording_server = MockServer::start();
    recording_server.forward_to(target_server.base_url(), |rule| {
        rule.filter(|when| {
            when.any_request();
        });
    });
    let recording = recording_server.record(|rule| {
        rule.filter(|when| {
            when.any_request();
        });
    });

    Client::new().get(recording_server.url("/hello")).send().unwrap();

    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("recording_save_test");
    std::fs::remove_dir_all(&dir).ok();

    // Both saves almost always land in the same second, so they would get
    // the same timestamped name.
    let first = recording.save_to(&dir, "scenario").unwrap();
    let second = recording.save_to(&dir, "scenario").unwrap();

    assert_ne!(first, second);
    assert!(first.exists());
    assert!(second.exists());
}

#[test]
fn a_recording_saved_from_a_remote_server_can_be_played_back() {
    crate::with_standalone_server();
    let server = MockServer::connect("localhost:5050");
    server.mock(|when, then| {
        when.path("/hello");
        then.status(202).body("hi");
    });
    let mut recording = server.record(|rule| {
        rule.filter(|when| {
            when.any_request();
        });
    });

    Client::new().get(server.url("/hello")).send().unwrap();

    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("remote_recording_save_test");
    let path = recording.save_to(&dir, "scenario").unwrap();

    let playback_server = MockServer::start();
    playback_server.playback(path);

    let response = Client::new().get(playback_server.url("/hello")).send().unwrap();
    assert_eq!(response.status(), 202);
    assert_eq!(response.text().unwrap(), "hi");

    recording.delete();
    let err = recording.save_to(&dir, "scenario").unwrap_err();
    assert_eq!(err.to_string(), "No recording data available");
}
