    use super::rooms_work_tests::{refusal, KEY};
    use super::{Client, MemoryPreset, MemoryTools, Rooms, ToolFormat};

    static ON_TABLET: MemoryPreset =
        MemoryPreset { tag: "T-2", model: "tablet-2", photos: 3, live: false, own_words: true, diversity: None };

    fn search_of(tools: &MemoryTools) -> serde_json::Value {
        tools.definitions(ToolFormat::Anthropic).into_iter().find(|t| t["name"] == "memory_search").unwrap()
    }

    #[test]
    fn the_memory_tools_offer_rooms_only_on_a_model_that_keeps_them() {
        let mem = Client::with_base_url(KEY, "http://127.0.0.1:9");
        assert!(
            super::MEMORY_PRESETS.iter().all(|p| super::has_rooms(p.model)),
            "memory_search offers rooms on every preset, so every preset is on a model that keeps them"
        );
        let tools = mem.memory_tools_preset("u", Some(Rooms::All), "S-2").unwrap();
        assert!(search_of(&tools)["input_schema"]["properties"]["rooms"].is_object());
        let said = refusal(mem.memory_tools_on(&ON_TABLET, Some("u"), Some(Rooms::All)).map(|_| ()));
        assert_eq!(
            said,
            "model \"tablet-2\" has no rooms (the last three days by part of the day are Scroll 2's): leave out rooms.",
            "a preset on a model with no rooms refuses them when the tools are made"
        );
        let plain = mem.memory_tools_on(&ON_TABLET, Some("u"), Some(Rooms::None)).unwrap();
        let search = search_of(&plain);
        let names: Vec<&String> = search["input_schema"]["properties"].as_object().unwrap().keys().collect();
        assert_eq!(names, ["query"], "tools on a model with no rooms offer the model no rooms");
        assert!(!search["description"].as_str().unwrap().contains("rooms"));
    }
