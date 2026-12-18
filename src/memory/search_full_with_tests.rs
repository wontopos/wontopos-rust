    use super::tests::{http, mock_server_recording};
    use super::{Client, RecallOpts, SearchOpts, WosError, WARNED_FILTER_KEYS};

    fn body(raw: &str) -> serde_json::Value {
        serde_json::from_str(raw.split("\r\n\r\n").nth(1).expect("no body")).expect("not JSON")
    }

    #[tokio::test(flavor = "current_thread")]
    async fn filters_and_images_travel_together() {
        let payload = "{\"memories\":[{\"id\":\"m1\"}],\"self_memories\":[{\"id\":\"s1\"}],\
                       \"images\":[{\"id\":\"i1\"}],\"verify_used\":1}";
        let (base, seen) = mock_server_recording(vec![http("200 OK", "", payload)]);
        let mem = Client::with_base_url("wos-test-xxxxxxxxxx", &base);
        let r = mem
            .search_full_with(
                "photos from june",
                "alice",
                10,
                &SearchOpts { max_images: Some(3), ..Default::default() },
                serde_json::json!({
                    "filters": {"event_from": "2026-06-01", "event_to": "2026-06-30"},
                    "speaker": "Bob",
                    "max_images": 1,
                    "user_id": "bob",
                    "query": "smuggled",
                    "max_results": 50,
                }),
            )
            .await
            .unwrap();
        assert_eq!(r.memories.len(), 1);
        assert_eq!(r.self_memories.len(), 1);
        assert_eq!(r.images.len(), 1);
        assert_eq!(r.verify_used, Some(1));
        let b = body(&seen.lock().unwrap()[0]);
        assert_eq!(b["filters"]["event_from"], "2026-06-01");
        assert_eq!(b["speaker"], "Bob");
        assert_eq!(b["max_images"], 3, "opts win over extra");
        assert_eq!(b["user_id"], "alice", "reserved fields win over extra");
        assert_eq!(b["query"], "photos from june");
        assert_eq!(b["max_results"], 10);
        assert!(b.get("verify").is_none(), "an unset option is not sent");
    }

    #[tokio::test(flavor = "current_thread")]
    async fn unknown_filters_are_warned_about_and_limits_checked() {
        let (base, seen) = mock_server_recording(vec![http("200 OK", "", "{\"memories\":[]}")]);
        let mem = Client::with_base_url("wos-test-xxxxxxxxxx", &base);
        match mem
            .search_full_with("q", "alice", 50, &SearchOpts::default(), serde_json::json!({}))
            .await
        {
            Err(WosError::Api { status: 400, message, .. }) => assert!(message.contains("between 5 and 20")),
            other => panic!("expected a local refusal, got {other:?}"),
        }
        mem.search_full_with(
            "q",
            "alice",
            10,
            &SearchOpts::default(),
            serde_json::json!({"filters": {"evnt_from_sfw": "2026-01-01"}}),
        )
        .await
        .unwrap();
        let hit = WARNED_FILTER_KEYS
            .get()
            .map(|m| m.lock().unwrap().contains("evnt_from_sfw"))
            .unwrap_or(false);
        assert!(hit, "an unknown filter key must be warned about");
        assert_eq!(seen.lock().unwrap().len(), 1, "only the valid call is sent");
    }

    #[tokio::test(flavor = "current_thread")]
    async fn expand_goes_out_only_when_it_is_set() {
        let ok = || http("200 OK", "", "{\"memories\":[]}");
        let (base, seen) = mock_server_recording(vec![ok(), ok(), ok(), ok(), ok(), ok()]);
        let mem = Client::with_base_url("wos-test-xxxxxxxxxx", &base);
        let on = SearchOpts { expand: Some(true), ..Default::default() };
        let off = SearchOpts { expand: Some(false), ..Default::default() };
        mem.search_opts("q", "alice", 10, &on).await.unwrap();
        mem.search_full("q", "alice", 10, &off).await.unwrap();
        mem.search_full_with("q", "alice", 10, &on, serde_json::json!({"expand": false})).await.unwrap();
        mem.search_opts("q", "alice", 10, &SearchOpts { verify: Some(2), ..Default::default() }).await.unwrap();
        mem.search_with("q", "alice", 10, serde_json::json!({"expand": true})).await.unwrap();
        mem.search_self_with("q", "alice", 10, serde_json::json!({"expand": null})).await.unwrap();
        let sent: Vec<serde_json::Value> = seen.lock().unwrap().iter().map(|r| body(r)["expand"].clone()).collect();
        assert_eq!(
            sent,
            vec![serde_json::json!(true), serde_json::json!(false), serde_json::json!(true), serde_json::Value::Null, serde_json::json!(true), serde_json::Value::Null],
            "opts win over extra; unset is not sent"
        );
        for i in [3, 5] {
            assert!(body(&seen.lock().unwrap()[i]).get("expand").is_none(), "call {i}: a null would turn off the model's own default");
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn expand_that_is_not_true_or_false_is_refused_before_sending() {
        let (base, seen) = mock_server_recording(vec![]);
        let mem = Client::with_base_url("wos-test-xxxxxxxxxx", &base);
        for bad in [serde_json::json!("yes"), serde_json::json!(1), serde_json::json!([true])] {
            match mem.search_with("q", "alice", 10, serde_json::json!({ "expand": bad.clone() })).await {
                Err(WosError::Api { status: 400, message }) => assert_eq!(message, format!("expand must be true or false, got {bad}.")),
                other => panic!("expected a local refusal for {bad}, got {other:?}"),
            }
        }
        assert!(seen.lock().unwrap().is_empty());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn a_whole_float_is_shown_as_python_and_typescript_show_it() {
        let (base, seen) = mock_server_recording(vec![]);
        let mem = Client::with_base_url("wos-test-xxxxxxxxxx", &base);
        for (field, value, said) in [
            ("expand", serde_json::json!(1.0), "expand must be true or false, got 1."),
            ("verify", serde_json::json!(1.5), "verify must be an integer between 0 and 3, got 1.5."),
            ("verify", serde_json::json!(4.0), "verify must be an integer between 0 and 3, got 4."),
        ] {
            match mem.search_with("q", "alice", 10, serde_json::json!({ field: value })).await {
                Err(WosError::Api { status: 400, message }) => assert_eq!(message, said),
                other => panic!("expected a local refusal for {field} {value}, got {other:?}"),
            }
        }
        assert!(seen.lock().unwrap().is_empty());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn a_model_name_that_is_not_one_is_refused_as_such_even_with_rooms() {
        let (base, seen) = mock_server_recording(vec![]);
        for model in ["tablet 2", "scroll-2\n"] {
            let mem = Client::with_base_url("wos-test-xxxxxxxxxx", &base).with_model(model);
            let rooms = mem.recall_rooms("q", "alice", "m0", &RecallOpts::default()).await.unwrap_err();
            let plain = mem.recall("q", "alice").await.unwrap_err();
            assert_eq!(rooms.to_string(), plain.to_string(), "{model:?}");
            assert!(rooms.to_string().contains("invalid model name"), "{rooms}");
        }
        assert!(seen.lock().unwrap().is_empty());
    }
