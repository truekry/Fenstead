//! Addresses, model lists and context windows.

use super::*;

fn read_request(stream: &mut std::net::TcpStream) -> (String, String, String) {
    let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
    let mut request_line = String::new();
    reader.read_line(&mut request_line).expect("request line");
    let mut headers = String::new();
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
        headers.push_str(&line);
    }
    let mut body = vec![0u8; content_length];
    if content_length > 0 {
        reader.read_exact(&mut body).expect("request body");
    }
    (
        request_line,
        headers,
        String::from_utf8_lossy(&body).into_owned(),
    )
}

fn respond(
    stream: &mut std::net::TcpStream,
    status_line: &str,
    content_type: &str,
    body: &str,
) {
    let response = format!(
        "HTTP/1.1 {status_line}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

#[test]
fn error_details_are_readable_for_common_shapes() {
    assert_eq!(
        error_detail(500, r#"{"error":{"message":"boom"}}"#),
        "HTTP 500: boom"
    );
    assert_eq!(
        error_detail(401, r#"{"error":"invalid key"}"#),
        "HTTP 401: invalid key"
    );
    assert_eq!(
        error_detail(429, r#"{"message":"slow down"}"#),
        "HTTP 429: slow down"
    );
    assert_eq!(
        error_detail(404, r#"{"detail":"Not Found"}"#),
        "HTTP 404: Not Found"
    );
    assert_eq!(
        error_detail(502, "  gateway down \n"),
        "HTTP 502: gateway down"
    );
    assert_eq!(error_detail(500, ""), "HTTP 500");
    assert_eq!(
        error_detail(500, r#"{"reason":"bad"}"#),
        r#"HTTP 500: {"reason":"bad"}"#
    );
}

#[test]
fn a_bare_address_gets_a_scheme() {
    assert_eq!(
        endpoint("192.168.10.20:5001/v1"),
        "http://192.168.10.20:5001/v1/chat/completions"
    );
    assert_eq!(
        models_endpoint("192.168.10.20:5001/v1"),
        "http://192.168.10.20:5001/v1/models"
    );
    // A pasted full chat route still reaches the catalogue next to it.
    assert_eq!(
        models_endpoint("192.168.10.20:5001/v1/chat/completions"),
        "http://192.168.10.20:5001/v1/models"
    );
    assert_eq!(
        models_endpoint("https://api.openai.com/v1/chat/completions/"),
        "https://api.openai.com/v1/models"
    );
    // A public name is assumed to speak HTTPS, not HTTP.
    assert_eq!(
        endpoint("api.openai.com/v1"),
        "https://api.openai.com/v1/chat/completions"
    );
    assert_eq!(
        endpoint("https://api.openai.com/v1/"),
        "https://api.openai.com/v1/chat/completions"
    );
    // A leftover https:// from a preset meets a local server with plain
    // HTTP — otherwise the TLS handshake fails as "corrupt message".
    assert_eq!(
        endpoint("https://192.168.10.20:5001/v1"),
        "http://192.168.10.20:5001/v1/chat/completions"
    );
    assert_eq!(
        endpoint("https://localhost:8080/v1"),
        "http://localhost:8080/v1/chat/completions"
    );
    // The server root keeps the scheme rule too.
    assert_eq!(origin("192.168.10.20:5001/v1"), "http://192.168.10.20:5001");
    assert_eq!(
        origin("https://api.openai.com/v1"),
        "https://api.openai.com"
    );
}

#[test]
fn a_context_window_is_read_from_common_shapes() {
    // KoboldCpp answers with a bare number.
    assert_eq!(context_from_text("8192"), Some(8192));
    assert_eq!(context_from_text(" 4096\n"), Some(4096));
    // llama.cpp /props keeps it under default_generation_settings.n_ctx.
    assert_eq!(
        context_from_text(r#"{"default_generation_settings":{"n_ctx":4096}}"#),
        Some(4096)
    );
    // OpenRouter and vLLM name it per model.
    assert_eq!(
        context_from_text(r#"{"data":[{"id":"x","context_length":131072}]}"#),
        Some(131072)
    );
    // A one-field wrapper is still a clear statement.
    assert_eq!(context_from_text(r#"{"value":8192}"#), Some(8192));
    assert_eq!(context_from_text("not a number"), None);
    assert_eq!(context_from_text("0"), None);
}

#[test]
fn the_context_belongs_to_the_chosen_model() {
    let value: Value = serde_json::from_str(
        r#"{"data":[{"id":"small","context_length":4096},{"id":"big","context_length":32768}]}"#,
    )
    .expect("json");
    assert_eq!(context_for_model(&value, "big"), Some(32768));
    assert_eq!(context_for_model(&value, "small"), Some(4096));
    // Without a match the first entry is the best guess.
    assert_eq!(context_for_model(&value, ""), Some(4096));

    let ollama: Value = serde_json::from_str(
        r#"{"models":[{"name":"small","n_ctx":2048},{"name":"big","n_ctx":8192}]}"#,
    )
    .expect("json");
    assert_eq!(context_for_model(&ollama, "big"), Some(8192));
}

#[test]
fn a_local_server_reports_its_context() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
        let mut request_line = String::new();
        reader.read_line(&mut request_line).expect("request line");
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                break;
            }
            if line == "\r\n" || line == "\n" {
                break;
            }
        }
        assert!(
            request_line.contains("GET /props"),
            "request was {request_line:?}"
        );
        let body = r#"{"default_generation_settings":{"n_ctx":4096}}"#;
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
        api_key: String::new(),
        ..Default::default()
    };
    assert_eq!(context_from_server(&settings), Some(4096));
    worker.join().expect("mock server finished");
}

#[test]
fn koboldcpp_reports_its_context_at_the_root() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        // /props and /api/v0/models are not there; the third request is
        // KoboldCpp's own endpoint, answering with a bare number.
        for answer in [None, None, Some("8192")] {
            let (mut stream, _) = listener.accept().expect("accept request");
            let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
            let mut request_line = String::new();
            reader.read_line(&mut request_line).expect("request line");
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 {
                    break;
                }
                if line == "\r\n" || line == "\n" {
                    break;
                }
            }
            let response = match answer {
                Some(body) => format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                ),
                None => "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
            };
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
        }
    });
    let settings = AiSettings {
        base_url: format!("http://{address}/v1"),
        api_key: String::new(),
        ..Default::default()
    };
    assert_eq!(context_from_server(&settings), Some(8192));
    worker.join().expect("mock server finished");
}

#[test]
fn model_lists_come_in_two_shapes() {
    let openai = parse_models(r#"{"data":[{"id":"zeta"},{"id":"alpha"}]}"#).expect("openai shape");
    assert_eq!(openai, vec!["alpha", "zeta"]);
    let ollama = parse_models(r#"{"models":[{"name":"llama3.2"},{"name":"qwen2.5"}]}"#)
        .expect("ollama shape");
    assert_eq!(ollama, vec!["llama3.2", "qwen2.5"]);
    assert!(parse_models(r#"{"data":[]}"#).is_err());
    assert!(parse_models("<html>not json</html>").is_err());
}

#[test]
fn models_are_asked_from_the_endpoint() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
        let mut request_line = String::new();
        reader.read_line(&mut request_line).expect("request line");
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                break;
            }
            if line == "\r\n" || line == "\n" {
                break;
            }
        }
        assert!(
            request_line.contains("GET /v1/models"),
            "request was {request_line:?}"
        );
        let body = r#"{"data":[{"id":"zeta-7b","context_length":8192},{"id":"alpha-3b","context_length":4096}]}"#;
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
        api_key: String::new(),
        model: "zeta-7b".to_string(),
        ..Default::default()
    };
    let models = list_models(&settings).expect("models");
    assert_eq!(models.names, vec!["alpha-3b", "zeta-7b"]);
    assert_eq!(models.context_limit, Some(8192));
    worker.join().expect("mock server finished");
}

#[test]
fn models_are_fetched_with_the_key_and_context_falls_back_to_the_server() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept models request");
        let (request_line, headers, _) = read_request(&mut stream);
        assert!(
            request_line.contains("GET /v1/models"),
            "request was {request_line:?}"
        );
        assert!(
            headers
                .to_ascii_lowercase()
                .contains("authorization: bearer test-secret"),
            "headers were {headers:?}"
        );
        respond(
            &mut stream,
            "200 OK",
            "application/json",
            r#"{"data":[{"id":"only-model"}]}"#,
        );
        drop(stream);

        let (mut stream, _) = listener.accept().expect("accept props request");
        let (request_line, headers, _) = read_request(&mut stream);
        assert!(
            request_line.contains("GET /props"),
            "request was {request_line:?}"
        );
        assert!(
            headers
                .to_ascii_lowercase()
                .contains("authorization: bearer test-secret"),
            "headers were {headers:?}"
        );
        respond(
            &mut stream,
            "200 OK",
            "application/json",
            r#"{"default_generation_settings":{"n_ctx":16384}}"#,
        );
    });
    let settings = AiSettings {
        base_url: format!("http://{address}/v1"),
        api_key: "test-secret".to_string(),
        model: "only-model".to_string(),
        ..Default::default()
    };
    let models = list_models(&settings).expect("models");
    assert_eq!(models.names, vec!["only-model"]);
    assert_eq!(models.context_limit, Some(16384));
    worker.join().expect("mock server finished");
}

#[test]
fn lm_studio_context_is_read_when_props_is_missing() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept props request");
        let (request_line, _, _) = read_request(&mut stream);
        assert!(
            request_line.contains("GET /props"),
            "request was {request_line:?}"
        );
        respond(&mut stream, "404 Not Found", "application/json", "");
        drop(stream);

        let (mut stream, _) = listener.accept().expect("accept catalogue request");
        let (request_line, _, _) = read_request(&mut stream);
        assert!(
            request_line.contains("GET /api/v0/models"),
            "request was {request_line:?}"
        );
        respond(
            &mut stream,
            "200 OK",
            "application/json",
            r#"{"data":[{"id":"small","max_context_length":2048},{"id":"big","max_context_length":8192}]}"#,
        );
    });
    let settings = AiSettings {
        base_url: format!("http://{address}/v1"),
        model: "big".to_string(),
        ..Default::default()
    };
    assert_eq!(context_from_server(&settings), Some(8192));
    worker.join().expect("mock server finished");
}

#[test]
fn model_list_errors_reach_the_caller() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let _ = read_request(&mut stream);
        respond(
            &mut stream,
            "401 Unauthorized",
            "application/json",
            r#"{"error":"invalid key"}"#,
        );
    });
    let settings = AiSettings {
        base_url: format!("http://{address}/v1"),
        api_key: "wrong".to_string(),
        ..Default::default()
    };
    assert_eq!(
        list_models(&settings)
            .err()
            .expect("the models request must fail"),
        "HTTP 401: invalid key"
    );
    worker.join().expect("mock server finished");

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let _ = read_request(&mut stream);
        respond(
            &mut stream,
            "404 Not Found",
            "application/json",
            r#"{"detail":"Not Found"}"#,
        );
    });
    let settings = AiSettings {
        base_url: format!("http://{address}/v1"),
        api_key: "test".to_string(),
        ..Default::default()
    };
    let error = list_models(&settings)
        .err()
        .expect("the models request must fail");
    assert!(error.contains("does not list its models"), "{error}");
    worker.join().expect("mock server finished");
}

#[test]
fn connection_check_reports_models_and_probes_the_chat_route() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let (request_line, _, _) = read_request(&mut stream);
        assert!(
            request_line.contains("GET /v1/models"),
            "request was {request_line:?}"
        );
        respond(
            &mut stream,
            "200 OK",
            "application/json",
            r#"{"data":[{"id":"alpha"},{"id":"beta"}]}"#,
        );
    });
    let settings = AiSettings {
        base_url: format!("http://{address}/v1"),
        model: "alpha".to_string(),
        ..Default::default()
    };
    assert_eq!(
        test_endpoint(&settings).unwrap(),
        "Connected (HTTP 200). 2 models are listed."
    );
    worker.join().expect("mock server finished");

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept models request");
        let (request_line, _, _) = read_request(&mut stream);
        assert!(
            request_line.contains("GET /v1/models"),
            "request was {request_line:?}"
        );
        respond(&mut stream, "404 Not Found", "application/json", "");
        drop(stream);

        let (mut stream, _) = listener.accept().expect("accept chat probe");
        let (request_line, headers, body) = read_request(&mut stream);
        assert!(
            request_line.contains("POST /v1/chat/completions"),
            "request was {request_line:?}"
        );
        assert!(
            headers
                .to_ascii_lowercase()
                .contains("content-type: application/json"),
            "headers were {headers:?}"
        );
        let request: Value = serde_json::from_str(&body).expect("probe json");
        assert_eq!(request["model"], "mock");
        assert_eq!(request["stream"], Value::Null);
        assert_eq!(request["messages"][0]["role"], "user");
        assert_eq!(request["max_tokens"], 8);
        respond(
            &mut stream,
            "200 OK",
            "application/json",
            r#"{"choices":[{"message":{"content":"ready"}}]}"#,
        );
    });
    let settings = AiSettings {
        base_url: format!("http://{address}/v1"),
        model: "mock".to_string(),
        ..Default::default()
    };
    assert_eq!(
        test_endpoint(&settings).unwrap(),
        "Connected (HTTP 200). The model answered."
    );
    worker.join().expect("mock server finished");
}

#[test]
fn empty_and_demo_endpoints_are_rejected_without_a_request() {
    let empty = AiSettings {
        base_url: "   ".to_string(),
        api_key: "test-key".to_string(),
        ..Default::default()
    };
    assert_eq!(
        list_models(&empty)
            .err()
            .expect("an empty address must fail"),
        "Add an endpoint address first."
    );
    assert_eq!(
        test_endpoint(&empty).unwrap_err(),
        "Add an endpoint address first."
    );

    let demo = AiSettings {
        base_url: "https://api.openai.com/v1".to_string(),
        api_key: String::new(),
        ..Default::default()
    };
    let error = test_endpoint(&demo).unwrap_err();
    assert!(error.contains("demo writer is active"), "{error}");
}

#[test]
fn a_dropped_connection_is_reported_as_unreachable() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let _ = read_request(&mut stream);
        drop(stream);
    });
    let settings = AiSettings {
        base_url: format!("http://{address}/v1"),
        ..Default::default()
    };
    let error = test_endpoint(&settings).unwrap_err();
    assert!(
        error.starts_with("Could not reach the endpoint."),
        "{error}"
    );
    worker.join().expect("mock server finished");
}
