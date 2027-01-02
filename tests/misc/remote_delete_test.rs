//! Deleting something that is already gone works with a remote server, as it does with a local one.

use httpmock::MockServer;

use crate::with_standalone_server;

#[test]
fn a_mock_can_be_deleted_twice() {
    with_standalone_server();
    let server = MockServer::connect("localhost:5050");
    let mut mock = server.mock(|when, then| {
        when.path("/hello");
        then.status(200);
    });

    mock.delete();
    mock.delete();
}

#[test]
fn a_mock_can_be_deleted_after_a_reset() {
    with_standalone_server();
    let server = MockServer::connect("localhost:5050");
    let mut mock = server.mock(|when, then| {
        when.path("/hello");
        then.status(200);
    });

    server.reset();
    mock.delete();
}

#[cfg(feature = "proxy")]
#[test]
fn rules_can_be_deleted_twice() {
    with_standalone_server();
    let server = MockServer::connect("localhost:5050");
    let mut forwarding_rule = server.forward_to("http://localhost:8080", |rule| {
        rule.filter(|when| {
            when.path("/hello");
        });
    });
    let mut proxy_rule = server.proxy(|rule| {
        rule.filter(|when| {
            when.path("/hello");
        });
    });

    forwarding_rule.delete();
    forwarding_rule.delete();
    proxy_rule.delete();
    proxy_rule.delete();
}

#[cfg(feature = "record")]
#[test]
fn a_recording_can_be_deleted_twice() {
    with_standalone_server();
    let server = MockServer::connect("localhost:5050");
    let mut recording = server.record(|rule| {
        rule.filter(|when| {
            when.path("/hello");
        });
    });

    recording.delete();
    recording.delete();
}
