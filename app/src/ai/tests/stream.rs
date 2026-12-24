//! Reading an answer frame by frame from a small local server.

use super::*;
use std::net::TcpStream;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn read_http_json(stream: &mut TcpStream) -> Value {
    let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
    let mut request_line = String::new();
    reader.read_line(&mut request_line).expect("request line");
    let mut content_length = 0usize;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        if line == "\r\n" || line == "\n" {
            break;
        }
        if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            content_length = value.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; content_length];
    let _ = reader.read_exact(&mut body);
    serde_json::from_slice(&body).expect("request json")
}

fn start_sse(stream: &mut std::net::TcpStream) {
    let _ = stream.write_all(
        b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
    );
    let _ = stream.flush();
}

fn send_sse(stream: &mut TcpStream, payload: &str) {
    let _ = write!(stream, "data: {payload}\n\n");
    let _ = stream.flush();
}

fn test_settings(address: std::net::SocketAddr) -> AiSettings {
    AiSettings {
        base_url: format!("http://{address}/v1"),
        api_key: "test-key".to_string(),
        model: "mock".to_string(),
        ..Default::default()
    }
}

fn respond_http(stream: &mut TcpStream, status: &str, content_type: &str, body: &str) {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

fn accept_with_deadline(listener: &TcpListener) -> TcpStream {
    listener.set_nonblocking(true).expect("nonblocking listener");
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(false).expect("blocking stream");
                return stream;
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(
                    Instant::now() < deadline,
                    "mock server timed out waiting for a request"
                );
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(error) => panic!("accept failed: {error}"),
        }
    }
}

#[test]
fn sse_lines_become_frames() {
    let mut lines = SseLines::default();
    // A payload split over two data lines is one frame.
    assert!(lines.push("data: {\"choices\":").is_empty());
    assert_eq!(
        lines.push("data: []}"),
        vec![SseFrame::Data("{\"choices\":\n[]}".to_string())]
    );
    // A complete payload needs no blank line after it.
    assert_eq!(
        lines.push("data: {\"x\":1}\r"),
        vec![SseFrame::Data("{\"x\":1}".to_string())]
    );
    // Comments and event names carry nothing.
    assert!(lines.push(": keep-alive").is_empty());
    assert!(lines.push("event: message").is_empty());
    assert_eq!(lines.push("data: [DONE]"), vec![SseFrame::Done]);

    // A final frame without a blank line is flushed at the end.
    let mut tail = SseLines::default();
    assert!(tail.push("data: not json").is_empty());
    assert_eq!(tail.finish(), vec![SseFrame::Data("not json".to_string())]);
}

#[test]
fn a_streamed_reply_arrives_piece_by_piece() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let request = read_http_json(&mut stream);
        assert_eq!(request["stream"], true, "the request must ask for a stream");
        start_sse(&mut stream);
        for piece in ["The ", "bell ", "answered."] {
            send_sse(
                &mut stream,
                &json!({"choices": [{"delta": {"content": piece}}]}).to_string(),
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        send_sse(
            &mut stream,
            &json!({"choices": [{"delta": {}, "finish_reason": "stop"}]}).to_string(),
        );
        send_sse(&mut stream, "[DONE]");
    });
    let settings = AiSettings {
        base_url: format!("http://{address}/v1"),
        api_key: "test-key".to_string(),
        model: "mock".to_string(),
        ..Default::default()
    };
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let mut deltas: Vec<String> = Vec::new();
    let reply = stream_with_target(
        &settings,
        "Continue the scene.",
        &[],
        "",
        None,
        0,
        true,
        &cancel,
        &mut |delta| deltas.push(delta.to_string()),
    )
    .expect("streamed reply");

    assert_eq!(deltas, vec!["The ", "bell ", "answered."]);
    assert_eq!(reply.text, "The bell answered.");
    assert!(!reply.truncated);
    worker.join().expect("mock server finished");
}

#[test]
fn a_server_that_ignores_stream_still_answers() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let request = read_http_json(&mut stream);
        assert_eq!(request["stream"], true);
        let body = r#"{"choices":[{"message":{"role":"assistant","content":"The bell answered."},"finish_reason":"stop"}]}"#;
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();
    });
    let settings = AiSettings {
        base_url: format!("http://{address}/v1"),
        api_key: "test-key".to_string(),
        model: "mock".to_string(),
        ..Default::default()
    };
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let mut deltas: Vec<String> = Vec::new();
    let reply = stream_with_target(
        &settings,
        "Continue the scene.",
        &[],
        "",
        None,
        0,
        true,
        &cancel,
        &mut |delta| deltas.push(delta.to_string()),
    )
    .expect("plain reply");

    assert_eq!(deltas, vec!["The bell answered."]);
    assert_eq!(reply.text, "The bell answered.");
    worker.join().expect("mock server finished");
}

#[test]
fn a_cut_stream_is_continued_without_repeating_the_seam() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let mut requests = Vec::new();
        for round in 0..2 {
            let (mut stream, _) = listener.accept().expect("accept request");
            requests.push(read_http_json(&mut stream));
            start_sse(&mut stream);
            let (piece, reason) = if round == 0 {
                ("Mira opened the", "length")
            } else {
                ("the door and went in.", "stop")
            };
            send_sse(
                &mut stream,
                &json!({"choices": [{"delta": {"content": piece}, "finish_reason": reason}]})
                    .to_string(),
            );
            send_sse(&mut stream, "[DONE]");
        }
        requests
    });
    let settings = AiSettings {
        base_url: format!("http://{address}/v1"),
        api_key: "test-key".to_string(),
        model: "mock".to_string(),
        ..Default::default()
    };
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let mut deltas: Vec<String> = Vec::new();
    let reply = stream_with_target(
        &settings,
        "Summarize chapter two.",
        &[],
        "",
        None,
        90,
        true,
        &cancel,
        &mut |delta| deltas.push(delta.to_string()),
    )
    .expect("continued stream");

    assert_eq!(reply.text, "Mira opened the door and went in.");
    assert_eq!(
        deltas.concat(),
        reply.text,
        "the deltas must add up to the finished text"
    );

    let requests = worker.join().expect("mock server finished");
    assert_eq!(requests.len(), 2, "the cut stream must be continued once");
    assert_eq!(requests[0]["max_tokens"], 370);
    let messages = requests[1]["messages"].as_array().expect("messages");
    let last = messages.last().expect("last message");
    assert!(
        last["content"]
            .as_str()
            .unwrap_or_default()
            .contains("Continue exactly where you stopped"),
        "the follow-up must say what to do"
    );
}

#[test]
fn a_summary_is_not_continued_into_a_second_account() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("one request");
        let request = read_http_json(&mut stream);
        start_sse(&mut stream);
        send_sse(
            &mut stream,
            &json!({"choices": [{"delta": {"content": "It was a normal sunny day."}, "finish_reason": "length"}]})
                .to_string(),
        );
        send_sse(&mut stream, "[DONE]");
        request
    });
    let settings = AiSettings {
        base_url: format!("http://{address}/v1"),
        api_key: "test-key".to_string(),
        model: "mock".to_string(),
        ..Default::default()
    };
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let mut deltas: Vec<String> = Vec::new();
    let reply = stream_with_target(
        &settings,
        "Summarize the new chapter.",
        &[],
        "",
        None,
        200,
        false,
        &cancel,
        &mut |delta| deltas.push(delta.to_string()),
    )
    .expect("summary stream");

    assert_eq!(reply.text, "It was a normal sunny day.");
    assert!(
        reply.truncated,
        "the caller still needs to know the reply was cut"
    );
    // Only one request: a summary must never be stitched onto a second
    // account, which would store the same events twice.
    let _request = worker.join().expect("mock server finished");
    assert_eq!(deltas.concat(), reply.text);
}

#[test]
fn a_stream_can_be_stopped_between_frames() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let (finished, wait) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let _ = read_http_json(&mut stream);
        start_sse(&mut stream);
        send_sse(&mut stream, r#"{"choices":[{"delta":{"content":"First."}}]}"#);
        wait.recv_timeout(std::time::Duration::from_secs(5))
            .expect("cancellation must not need another server frame");
    });
    let settings = AiSettings {
        base_url: format!("http://{address}/v1"),
        api_key: "test-key".to_string(),
        model: "mock".to_string(),
        ..Default::default()
    };
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let mut deltas: Vec<String> = Vec::new();
    let reply = stream_with_target(
        &settings,
        "Continue the scene.",
        &[],
        "",
        None,
        0,
        true,
        &cancel,
        &mut |delta| {
            deltas.push(delta.to_string());
            cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        },
    )
    .expect("stopped stream");
    finished.send(()).expect("mock server still open");

    assert_eq!(deltas, vec!["First."]);
    assert_eq!(reply.text, "First.");
    worker.join().expect("mock server finished");
}

#[test]
fn an_error_frame_keeps_the_text_that_arrived() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let _ = read_http_json(&mut stream);
        start_sse(&mut stream);
        send_sse(
            &mut stream,
            &json!({"choices": [{"delta": {"content": "First."}}]}).to_string(),
        );
        send_sse(
            &mut stream,
            &json!({"error": {"message": "mock stream failure"}}).to_string(),
        );
    });
    let settings = AiSettings {
        base_url: format!("http://{address}/v1"),
        api_key: "test-key".to_string(),
        model: "mock".to_string(),
        ..Default::default()
    };
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let mut deltas: Vec<String> = Vec::new();
    let error = stream_with_target(
        &settings,
        "Continue the scene.",
        &[],
        "",
        None,
        0,
        true,
        &cancel,
        &mut |delta| deltas.push(delta.to_string()),
    )
    .expect_err("the error frame must end the request");

    assert!(error.contains("mock stream failure"), "{error}");
    assert_eq!(deltas, vec!["First."], "the caller keeps what arrived");
    worker.join().expect("mock server finished");
}

#[test]
fn a_local_endpoint_is_asked_not_to_think() {
    let local = AiSettings {
        base_url: "192.168.10.20:5001/v1".to_string(),
        ..Default::default()
    };
    let body = chat_body(&local, &[], 128, true);
    assert_eq!(
        body["chat_template_kwargs"]["enable_thinking"].as_bool(),
        Some(false)
    );
    assert_eq!(body["stream"].as_bool(), Some(true));

    let cloud = AiSettings {
        base_url: "https://api.openai.com/v1".to_string(),
        ..Default::default()
    };
    let body = chat_body(&cloud, &[], 128, true);
    assert!(body.get("chat_template_kwargs").is_none());
}

#[test]
fn sampling_settings_reach_the_body_only_when_moved_off_neutral() {
    let plain = AiSettings::default();
    let body = chat_body(&plain, &[], 128, true);
    assert!((body["temperature"].as_f64().unwrap() - 0.8).abs() < 1e-6);
    assert_eq!(body["top_p"].as_f64(), Some(1.0));
    assert_eq!(body["frequency_penalty"].as_f64(), Some(0.0));
    assert_eq!(body["presence_penalty"].as_f64(), Some(0.0));
    assert!(body.get("top_k").is_none());
    assert!(body.get("min_p").is_none());
    assert!(body.get("top_a").is_none());
    assert!(body.get("repetition_penalty").is_none());

    let tuned = AiSettings {
        top_p: 0.9,
        top_k: 40,
        min_p: 0.05,
        top_a: 0.2,
        repetition_penalty: 1.1,
        frequency_penalty: 0.1,
        presence_penalty: 0.2,
        ..Default::default()
    };
    let body = chat_body(&tuned, &[], 128, true);
    assert!((body["top_p"].as_f64().unwrap() - 0.9).abs() < 1e-6);
    assert_eq!(body["top_k"].as_u64(), Some(40));
    assert!((body["min_p"].as_f64().unwrap() - 0.05).abs() < 1e-6);
    assert!((body["top_a"].as_f64().unwrap() - 0.2).abs() < 1e-6);
    assert!((body["repetition_penalty"].as_f64().unwrap() - 1.1).abs() < 1e-6);
    assert!((body["frequency_penalty"].as_f64().unwrap() - 0.1).abs() < 1e-6);
    assert!((body["presence_penalty"].as_f64().unwrap() - 0.2).abs() < 1e-6);
}

#[test]
fn a_leading_bom_and_unspaced_done_are_understood() {
    let mut lines = SseLines::default();
    assert_eq!(
        lines.push("\u{feff}data:{\"x\":1}\r"),
        vec![SseFrame::Data("{\"x\":1}".to_string())]
    );
    assert_eq!(lines.push("data:[DONE]"), vec![SseFrame::Done]);
    assert!(lines.push("data:   ").is_empty());
    assert!(lines.finish().is_empty());
}

#[test]
fn stream_error_reads_object_string_and_empty_shapes() {
    assert_eq!(
        stream_error(&json!({"error": {"message": "boom"}})),
        Some("boom".to_string())
    );
    assert_eq!(
        stream_error(&json!({"error": "boom"})),
        Some("boom".to_string())
    );
    assert_eq!(
        stream_error(&json!({"error": {"message": "  "}})),
        Some("the endpoint reported an error".to_string())
    );
    assert_eq!(
        stream_error(&json!({"error": {}})),
        Some("the endpoint reported an error".to_string())
    );
    assert_eq!(stream_error(&json!({"error": null})), None);
    assert_eq!(stream_error(&json!({"choices": []})), None);
}

#[test]
fn a_done_frame_stops_later_frames() {
    let frames = vec![
        SseFrame::Done,
        SseFrame::Data(r#"{"choices":[{"delta":{"content":"late"}}]}"#.to_string()),
    ];
    let mut text = String::new();
    let mut truncated = false;
    let mut last = None;
    let mut done = false;
    let mut deltas = Vec::new();
    apply_sse_frames(
        frames,
        &mut text,
        &mut truncated,
        &mut last,
        &mut done,
        &mut |delta| deltas.push(delta.to_string()),
    )
    .expect("frames");
    assert!(done);
    assert!(text.is_empty());
    assert!(last.is_none());
    assert!(deltas.is_empty());
}

#[test]
fn an_sse_stream_without_blank_lines_is_read_to_done() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let _ = read_http_json(&mut stream);
        start_sse(&mut stream);
        let _ = write!(
            stream,
            "data: {}\ndata: {}\ndata: [DONE]\n",
            json!({"choices": [{"delta": {"content": "One. "}}]}),
            json!({"choices": [{"delta": {"content": "Two."}}]})
        );
        let _ = stream.flush();
    });
    let settings = test_settings(address);
    let cancel = AtomicBool::new(false);
    let mut deltas = Vec::new();
    let reply = stream_with_target(
        &settings,
        "Continue the scene.",
        &[],
        "",
        None,
        0,
        true,
        &cancel,
        &mut |delta| deltas.push(delta.to_string()),
    )
    .expect("stream without blank lines");
    assert_eq!(deltas, vec!["One. ", "Two."]);
    assert_eq!(reply.text, "One. Two.");
    assert!(!reply.truncated);
    worker.join().expect("mock server finished");
}

#[test]
fn a_whole_message_frame_survives_a_following_usage_frame() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let request = read_http_json(&mut stream);
        assert_eq!(request["stream"], true);
        start_sse(&mut stream);
        send_sse(
            &mut stream,
            &json!({"choices": [{"message": {"role": "assistant", "content": "Whole answer."}}]})
                .to_string(),
        );
        send_sse(
            &mut stream,
            &json!({"choices": [], "usage": {"total_tokens": 3}}).to_string(),
        );
        send_sse(&mut stream, "[DONE]");
    });
    let settings = test_settings(address);
    let cancel = AtomicBool::new(false);
    let mut deltas = Vec::new();
    let reply = stream_with_target(
        &settings,
        "Continue the scene.",
        &[],
        "",
        None,
        0,
        true,
        &cancel,
        &mut |delta| deltas.push(delta.to_string()),
    )
    .expect("whole message frame");
    assert_eq!(reply.text, "Whole answer.");
    assert_eq!(deltas, vec!["Whole answer."]);
    assert!(!reply.truncated);
    worker.join().expect("mock server finished");
}

#[test]
fn a_plain_error_body_is_reported_as_an_endpoint_error() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let _ = read_http_json(&mut stream);
        respond_http(
            &mut stream,
            "200 OK",
            "application/json",
            r#"{"error":{"message":"mock refusal"}}"#,
        );
    });
    let settings = test_settings(address);
    let cancel = AtomicBool::new(false);
    let mut deltas = Vec::new();
    let error = stream_with_target(
        &settings,
        "Continue the scene.",
        &[],
        "",
        None,
        0,
        true,
        &cancel,
        &mut |delta| deltas.push(delta.to_string()),
    )
    .expect_err("an error body must fail");
    assert_eq!(error, "The endpoint stopped the reply: mock refusal");
    assert!(deltas.is_empty());
    worker.join().expect("mock server finished");
}

#[test]
fn a_plain_reply_reports_a_length_cut() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let _ = read_http_json(&mut stream);
        respond_http(
            &mut stream,
            "200 OK",
            "application/json",
            r#"{"choices":[{"message":{"content":"Cut short"},"finish_reason":"length"}]}"#,
        );
    });
    let settings = test_settings(address);
    let cancel = AtomicBool::new(false);
    let reply = stream_with_target(
        &settings,
        "Continue the scene.",
        &[],
        "",
        None,
        0,
        true,
        &cancel,
        &mut |_: &str| {},
    )
    .expect("plain reply");
    assert_eq!(reply.text, "Cut short");
    assert!(reply.truncated);
    worker.join().expect("mock server finished");
}

#[test]
fn a_request_cancelled_before_it_starts_never_reaches_the_server() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    listener.set_nonblocking(true).expect("nonblocking listener");
    let contacted = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&contacted);
    let worker = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_millis(150);
        while Instant::now() < deadline {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    flag.store(true, std::sync::atomic::Ordering::SeqCst);
                    let _ = stream.write_all(
                        b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                    );
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });
    let settings = test_settings(address);
    let cancel = AtomicBool::new(true);
    let mut deltas = Vec::new();
    let reply = stream_with_target(
        &settings,
        "Continue the scene.",
        &[],
        "",
        None,
        0,
        true,
        &cancel,
        &mut |delta| deltas.push(delta.to_string()),
    )
    .expect("cancelled request is not an error");
    assert_eq!(reply.text, "");
    assert!(!reply.truncated);
    assert!(deltas.is_empty());
    worker.join().expect("mock server finished");
    assert!(
        !contacted.load(std::sync::atomic::Ordering::SeqCst),
        "cancelled request must not open a connection"
    );
}

#[test]
fn cancelling_while_waiting_for_a_plain_reply_drops_it() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let (ready_tx, ready_rx) = mpsc::channel::<()>();
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let worker = std::thread::spawn(move || {
        let mut stream = accept_with_deadline(&listener);
        let _ = read_http_json(&mut stream);
        let _ = ready_tx.send(());
        let _ = go_rx.recv_timeout(Duration::from_secs(2));
        respond_http(
            &mut stream,
            "200 OK",
            "application/json",
            r#"{"choices":[{"message":{"content":"Late reply."},"finish_reason":"stop"}]}"#,
        );
    });
    let cancel = Arc::new(AtomicBool::new(false));
    let helper_cancel = Arc::clone(&cancel);
    let helper = std::thread::spawn(move || {
        if ready_rx.recv_timeout(Duration::from_secs(2)).is_ok() {
            helper_cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        let _ = go_tx.send(());
    });
    let settings = test_settings(address);
    let mut deltas = Vec::new();
    let reply = stream_with_target(
        &settings,
        "Continue the scene.",
        &[],
        "",
        None,
        0,
        true,
        cancel.as_ref(),
        &mut |delta| deltas.push(delta.to_string()),
    )
    .expect("cancelled plain reply");
    helper.join().expect("helper finished");
    worker.join().expect("mock server finished");
    assert_eq!(reply.text, "");
    assert!(deltas.is_empty());
}

#[test]
fn cancelling_during_a_continuation_round_keeps_only_the_visible_text() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let (ready_tx, ready_rx) = mpsc::channel::<()>();
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let worker = std::thread::spawn(move || {
        let mut stream = accept_with_deadline(&listener);
        let _ = read_http_json(&mut stream);
        start_sse(&mut stream);
        send_sse(
            &mut stream,
            &json!({"choices": [{"delta": {"content": "Mira opened the"}, "finish_reason": "length"}]})
                .to_string(),
        );
        send_sse(&mut stream, "[DONE]");
        drop(stream);

        let mut stream = accept_with_deadline(&listener);
        let _ = read_http_json(&mut stream);
        start_sse(&mut stream);
        send_sse(
            &mut stream,
            &json!({"choices": [{"delta": {"content": "the door"}}]}).to_string(),
        );
        let _ = ready_tx.send(());
        let _ = go_rx.recv_timeout(Duration::from_secs(2));
        send_sse(
            &mut stream,
            &json!({"choices": [{"delta": {"content": " and went in."}}]}).to_string(),
        );
        send_sse(&mut stream, "[DONE]");
    });
    let cancel = Arc::new(AtomicBool::new(false));
    let helper_cancel = Arc::clone(&cancel);
    let helper = std::thread::spawn(move || {
        if ready_rx.recv_timeout(Duration::from_secs(2)).is_ok() {
            std::thread::sleep(Duration::from_millis(150));
            helper_cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        let _ = go_tx.send(());
    });
    let settings = test_settings(address);
    let mut deltas = Vec::new();
    let reply = stream_with_target(
        &settings,
        "Summarize chapter two.",
        &[],
        "",
        None,
        90,
        true,
        cancel.as_ref(),
        &mut |delta| deltas.push(delta.to_string()),
    )
    .expect("cancelled continuation");
    helper.join().expect("helper finished");
    worker.join().expect("mock server finished");
    assert_eq!(reply.text, "Mira opened the");
    assert!(reply.truncated);
    assert_eq!(
        deltas.concat(),
        "Mira opened the",
        "nothing may arrive after the stop"
    );
}

#[test]
fn cancelling_before_the_whole_message_fallback_drops_it() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let (ready_tx, ready_rx) = mpsc::channel::<()>();
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let worker = std::thread::spawn(move || {
        let mut stream = accept_with_deadline(&listener);
        let _ = read_http_json(&mut stream);
        start_sse(&mut stream);
        send_sse(
            &mut stream,
            &json!({"choices": [{"message": {"role": "assistant", "content": "Late whole answer."}}]})
                .to_string(),
        );
        let _ = ready_tx.send(());
        let _ = go_rx.recv_timeout(Duration::from_secs(2));
        let _ = write!(stream, ": keep-alive\n\n");
        let _ = stream.flush();
    });
    let cancel = Arc::new(AtomicBool::new(false));
    let helper_cancel = Arc::clone(&cancel);
    let helper = std::thread::spawn(move || {
        if ready_rx.recv_timeout(Duration::from_secs(2)).is_ok() {
            std::thread::sleep(Duration::from_millis(150));
            helper_cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        let _ = go_tx.send(());
    });
    let settings = test_settings(address);
    let mut deltas = Vec::new();
    let reply = stream_with_target(
        &settings,
        "Continue the scene.",
        &[],
        "",
        None,
        0,
        true,
        cancel.as_ref(),
        &mut |delta| deltas.push(delta.to_string()),
    )
    .expect("cancelled fallback");
    helper.join().expect("helper finished");
    worker.join().expect("mock server finished");
    assert_eq!(reply.text, "");
    assert!(!reply.truncated);
    assert!(deltas.is_empty());
}
