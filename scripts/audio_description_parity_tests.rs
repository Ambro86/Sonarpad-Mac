fn chunks(bounds: &[f64]) -> Vec<AudioDescriptionPreparedChunk> {
    bounds.windows(2).map(|p| AudioDescriptionPreparedChunk {
        path: "prepared.mkv".into(), start_sec: p[0], end_sec: p[1],
    }).collect()
}

fn progress() -> AudioDescriptionAnalysisProgress {
    AudioDescriptionAnalysisProgress {
        layout: AudioDescriptionChunkLayout::from_chunks(AudioDescriptionChunkMode::Normal,
            &chunks(&[0.0, 180.0, 360.0])),
        resume: AudioDescriptionBridgeResume {
            completed_chunks: 1,
            descriptions: vec![serde_json::from_value(serde_json::json!({
                "start_sec": 100.0, "end_sec": 105.0, "text": "A door opens.",
                "visual_evidence_time_sec": 102.0,
            })).unwrap()],
            character_glossary: vec![], verified_nonverbal_ids: vec!["NV-1000".into()],
        },
    }
}

#[test]
fn ordinary_resume_keeps_all_work_and_metadata() {
    let resumed = progress().resume_on(&chunks(&[0.0, 180.0, 360.0])).unwrap();
    assert_eq!(resumed.completed_chunks, 1);
    assert_eq!(resumed.descriptions[0].visual_evidence_time_sec, Some(102.0));
    assert_eq!(resumed.verified_nonverbal_ids, ["NV-1000"]);
}

#[test]
fn compatibility_resume_remaps_completed_index_without_losing_work() {
    let resumed = progress().resume_on(&chunks(&[0.0, 60.0, 120.0, 180.0, 240.0, 360.0])).unwrap();
    assert_eq!(resumed.completed_chunks, 3);
    assert_eq!(resumed.descriptions.len(), 1);
}

#[test]
fn incompatible_boundary_and_start_are_rejected() {
    assert!(progress().resume_on(&chunks(&[0.0, 90.0, 200.0, 360.0])).is_err());
    assert!(progress().resume_on(&chunks(&[1.0, 180.0, 360.0])).is_err());
    let mut bad = progress();
    bad.resume.completed_chunks = 3;
    assert!(bad.resume_on(&chunks(&[0.0, 180.0, 360.0])).is_err());
}

fn legacy_checkpoint() -> serde_json::Value {
    serde_json::json!({
        "format":"sonarpad-audio-description-partial", "version":1,
        "source_path":"film.mkv", "output_mp3_path":"film.mp3", "source_file_size":1000,
        "source_duration_sec":360.0, "language_code":"it", "verbosity":"standard",
        "allow_extended_pauses":true, "recognize_characters":true,
        "save_project":true, "keep_character_catalog":true,
        "tts_engine":"system", "tts_voice":"voice", "rate":0, "pitch":0, "volume":100,
        "gemini_model":"test", "character_catalog":null, "completed_chunks":1, "total_chunks":2
    })
}

#[test]
fn legacy_checkpoint_preserves_normal_defaults_and_refuses_unknown_layout() {
    let checkpoint: AudioDescriptionPartialCheckpoint = serde_json::from_value(legacy_checkpoint()).unwrap();
    assert!(!checkpoint.allow_nonverbal_vocals);
    assert!(!checkpoint.allow_dialogue_overlap);
    assert!(checkpoint.user_prompt.is_empty());
    assert_eq!(checkpoint.source_volume, 1.0);
    assert_eq!(checkpoint.resume_for_chunks(&chunks(&[0.0, 180.0, 360.0])).unwrap().completed_chunks, 1);
    assert!(checkpoint.resume_for_chunks(&chunks(&[0.0, 90.0, 180.0, 360.0])).is_err());
}

#[test]
fn checkpoint_round_trip_keeps_compatibility_mode_and_vocal_verifications() {
    let mut checkpoint: AudioDescriptionPartialCheckpoint = serde_json::from_value(legacy_checkpoint()).unwrap();
    checkpoint.chunk_layout = Some(AudioDescriptionChunkLayout::from_chunks(
        AudioDescriptionChunkMode::Mp4, &chunks(&[0.0, 180.0, 360.0])));
    checkpoint.allow_nonverbal_vocals = true;
    checkpoint.allow_dialogue_overlap = true;
    checkpoint.user_prompt = "Descrivi soprattutto gli abiti.".into();
    checkpoint.source_volume = 0.35;
    checkpoint.verified_nonverbal_ids = vec!["NV-1000".into()];
    let restored: AudioDescriptionPartialCheckpoint = serde_json::from_slice(&serde_json::to_vec(&checkpoint).unwrap()).unwrap();
    assert_eq!(restored.chunk_layout.as_ref().unwrap().mode, AudioDescriptionChunkMode::Mp4);
    assert_eq!(restored.source_volume, 0.35);
    assert!(restored.allow_nonverbal_vocals);
    assert!(restored.allow_dialogue_overlap);
    assert_eq!(restored.user_prompt, checkpoint.user_prompt);
    assert_eq!(restored.resume_for_chunks(&chunks(&[0.0, 60.0, 120.0, 180.0, 360.0])).unwrap().completed_chunks, 3);
    assert_eq!(restored.verified_nonverbal_ids, ["NV-1000"]);
}

#[test]
fn checkpoint_round_trip_keeps_tmdb_cast_and_provisional_observations() {
    let mut raw = legacy_checkpoint();
    let cast = serde_json::json!({
        "id":"tmdb_1", "name":"Athena", "description":"Cast candidate", "provisional":true,
        "tmdb":{"actor_name":"Actor", "person_id":1, "production_id":2,
            "production_title":"Film", "media_type":"movie", "animation":false,
            "profile_image_url":"https://image.tmdb.org/t/p/w185/photo.jpg"}
    });
    raw["character_catalog"] = serde_json::json!({"name":"Film", "path":"", "characters":[cast.clone()]});
    raw["character_glossary"] = serde_json::json!([
        {"id":"tmdb_1", "name":"Atena", "description":"Velo chiaro", "provisional":true}
    ]);
    let saved: AudioDescriptionPartialCheckpoint = serde_json::from_value(raw).unwrap();
    let restored: AudioDescriptionPartialCheckpoint = serde_json::from_slice(&serde_json::to_vec(&saved).unwrap()).unwrap();
    let reference = &restored.character_catalog.as_ref().unwrap().characters[0];
    assert_eq!(reference.name, "Athena");
    assert_eq!(reference.tmdb.as_ref().unwrap().profile_image_url.as_deref(), Some("https://image.tmdb.org/t/p/w185/photo.jpg"));
    let resume = restored.resume_for_chunks(&chunks(&[0.0, 180.0, 360.0])).unwrap();
    assert_eq!(resume.completed_chunks, 1);
    assert_eq!(resume.character_glossary[0].name, "Atena");
    assert!(resume.character_glossary[0].provisional);
}

#[test]
fn actual_mix_adjusts_only_movie_volume_and_preserves_ducking() {
    let work = tempfile::tempdir().unwrap();
    let source = work.path().join("source.wav");
    let spec = WavSpec { channels: MIX_CHANNELS, sample_rate: MIX_SAMPLE_RATE,
        bits_per_sample: 16, sample_format: SampleFormat::Int };
    let mut writer = WavWriter::create(&source, spec).unwrap();
    for _ in 0..MIX_SAMPLE_RATE * 8 { writer.write_sample(4000i16).unwrap(); }
    writer.finalize().unwrap();
    let cue = ScheduledDescription {
        tts_rate_override: None,
        original_index: 0, text: "test".into(), desired_start_sec: 1.0,
        visual_evidence_time_sec: None, mandatory: false, slot_id: String::new(),
        slot_start_sec: None, slot_end_sec: None, start_sec: 1.0,
        pcm: vec![1000i16; MIX_SAMPLE_RATE as usize * 2].into(),
        duration_sec: 1.0, extended_pause: false,
    };
    let cancel = Arc::new(AtomicBool::new(false));
    for gain in [0.0, 0.5, 1.0, 2.0] {
        let output = work.path().join(format!("out-{gain}.wav"));
        assert_eq!(render_mix(&source, &output, &[cue.clone()], gain, &cancel).unwrap(), 4.0);
        let samples: Vec<i16> = WavReader::open(output).unwrap().samples().map(Result::unwrap).collect();
        assert_eq!(samples[0], (4000.0 * gain) as i16);
        let expected = (4000.0 * gain * 10f32.powf(DUCKING_DB / 20.0) + 1000.0) as i16;
        assert!((samples[MIX_SAMPLE_RATE as usize * 3] - expected).abs() <= 1);
    }
}

#[test]
fn source_gain_normalization_keeps_mute_and_clamps_bad_values() {
    for (value, expected) in [(0.0, 0.0), (-1.0, 0.0), (3.0, 2.0), (f32::NAN, 1.0), (f32::INFINITY, 1.0)] {
        assert_eq!(normalize_source_volume(value), expected);
    }
}

fn native_cue(duration: f64) -> SynthesizedDescription {
    SynthesizedDescription {
        tts_rate_override: None, original_index: 10, text: "A door opens.".into(),
        desired_start_sec: 1.0, visual_start_sec: 1.0, visual_evidence_time_sec: None,
        mandatory: true, slot_id: "slot".into(), slot_start_sec: Some(1.0),
        slot_end_sec: Some(4.0), pcm: Arc::from(vec![1000; (duration * MIX_SAMPLE_RATE as f64 * MIX_CHANNELS as f64) as usize]),
        duration_sec: duration,
    }
}

#[test]
fn native_rate_recovery_retries_up_to_twenty_percent_and_checks_real_duration() {
    for (original, actual, expected_rate, accepted) in [
        (3.2, 2.9, vec![10], true), (3.4, 2.95, vec![15], true),
        (3.5, 2.9, vec![20], true), (3.7, 2.9, vec![], false),
        (3.2, 3.1, vec![10, 15, 20], false),
        (3.2, 0.0, vec![10, 15, 20], false), (2.9, 2.9, vec![], true),
    ] {
        let cues = [native_cue(original)];
        let (mut scheduled, mut dropped) = schedule_descriptions(&cues, &[], 5.0, false);
        let mut rates = Vec::new();
        recover_descriptions_with_native_rate(None, &cues, &[], 5.0, 0, &mut scheduled, &mut dropped,
            |_, rate| { rates.push(rate); Ok(native_cue(actual).pcm) }).unwrap();
        assert_eq!(rates, expected_rate);
        assert_eq!(scheduled.len(), usize::from(accepted));
        assert_eq!(dropped.len(), usize::from(!accepted));
        if accepted { assert_eq!(scheduled[0].tts_rate_override, expected_rate.last().copied()); }
    }
}

#[test]
fn native_rate_does_not_take_accepted_space_or_compound_saved_rate() {
    let mut cues = [native_cue(3.2), native_cue(1.0)];
    cues[1].original_index = 11;
    let (mut scheduled, mut dropped) = schedule_descriptions(&cues, &[], 5.0, false);
    let pcm = scheduled[0].pcm.clone();
    recover_descriptions_with_native_rate(None, &cues, &[], 5.0, 0, &mut scheduled, &mut dropped,
        |_, _| panic!("no space remains")).unwrap();
    assert!(Arc::ptr_eq(&pcm, &scheduled[0].pcm));
    scheduled.clear();
    cues[0].tts_rate_override = Some(10);
    recover_descriptions_with_native_rate(None, &cues, &[], 5.0, 0, &mut scheduled, &mut dropped,
        |_, _| panic!("never compound saved acceleration")).unwrap();
    assert_eq!(dropped.len(), 1);
}

#[test]
fn native_rate_cancellation_and_errors_keep_the_rejected_cue() {
    for error in ["cancelled", "voice unavailable"] {
        let cues = [native_cue(3.2)];
        let (mut scheduled, mut dropped) = schedule_descriptions(&cues, &[], 5.0, false);
        let result = recover_descriptions_with_native_rate(None, &cues, &[], 5.0, 0,
            &mut scheduled, &mut dropped, |_, _| Err(error.into()));
        assert_eq!(result.is_err(), error == "cancelled");
        assert!(scheduled.is_empty());
        assert_eq!(dropped.len(), 1);
    }
}

#[test]
fn native_rate_project_roundtrip_and_legacy_default() {
    let mut cue = test_project_description(10, "A door opens.");
    cue.tts_rate_override = Some(10);
    let mut value = serde_json::to_value(&cue).unwrap();
    let mut restored: ProjectDescription = serde_json::from_value(value.clone()).unwrap();
    restored.text = "Edited phrase".into();
    assert_eq!(restored.tts_rate_override, Some(10));
    value.as_object_mut().unwrap().remove("tts_rate_override");
    let legacy: ProjectDescription = serde_json::from_value(value).unwrap();
    assert_eq!(legacy.tts_rate_override, None);
}

fn deferred_test_candidate(start: f64) -> BridgeDescription {
    serde_json::from_value(serde_json::json!({
        "start_sec": start, "end_sec": start + 8.0, "text": "Goku saluta.",
        "visual_start_sec": start, "visual_evidence_time_sec": start + 1.0,
    }))
    .unwrap()
}

#[test]
fn deferred_tts_fallback_preserves_normal_cues_and_reuses_native_rates() -> Result<(), String> {
    for (normal_ms, retry_ms, expected_rate) in [
        (1900, 0, Some(0)),
        (2200, 1990, Some(10)),
        (2300, 1990, Some(15)),
        (2400, 0, None),
        (2200, 2100, None),
    ] {
        let protected = [
            BridgeInterval {
                start_sec: 0.0,
                end_sec: 1.0,
            },
            BridgeInterval {
                start_sec: 4.0,
                end_sec: 20.0,
            },
        ];
        let normal = native_cue(1.0);
        let (mut scheduled, _) =
            schedule_descriptions(&[normal], &protected, 20.0, false);
        let original = scheduled[0].clone();
        let mut calls = Vec::new();
        let rejected = recover_deferred_descriptions(None,
            &[deferred_test_candidate(2.0)],
            100,
            &protected,
            20.0,
            0,
            &mut scheduled,
            |_, index, rate| {
                assert_eq!(index, 100);
                calls.push(rate);
                Ok(native_cue(if rate == 0 { normal_ms as f64 / 1000.0 } else { retry_ms as f64 / 1000.0 }).pcm)
            },
        )?;
        let unchanged = scheduled
            .iter()
            .find(|cue| cue.original_index == original.original_index)
            .unwrap();
        assert_eq!(unchanged.start_sec, original.start_sec);
        assert_eq!(unchanged.pcm, original.pcm);
        assert_eq!(unchanged.tts_rate_override, original.tts_rate_override);
        if let Some(rate) = expected_rate {
            assert_eq!(scheduled.len(), 2);
            assert!(rejected.is_empty());
            let recovered = scheduled
                .iter()
                .find(|cue| cue.original_index == 100)
                .unwrap();
            assert_eq!(recovered.tts_rate_override.unwrap_or(0), rate);
            assert!(recovered.start_sec >= 2.0);
            assert!(recovered.start_sec + recovered.duration_sec <= 4.0);
            assert_eq!(recovered.visual_evidence_time_sec, Some(3.0));

        } else {
            assert_eq!(scheduled.len(), 1);
            assert_eq!(rejected.len(), 1);
        }
        assert_eq!(calls[0], 0);
        assert!(calls.len() <= 4);
        assert!(calls.iter().all(|rate| [0, 10, 15, 20].contains(rate)));
    }
    Ok(())
}

#[test]
fn deferred_tts_fallback_skips_missing_nearby_space_and_keeps_new_cues_separate()
-> Result<(), String> {
    let protected = [BridgeInterval {
        start_sec: 3.0,
        end_sec: 30.0,
    }];
    let mut scheduled = Vec::new();
    let mut calls = 0;
    let rejected = recover_deferred_descriptions(None,
        &[
            deferred_test_candidate(1.0),
            deferred_test_candidate(1.5),
            deferred_test_candidate(20.0),
        ],
        100,
        &protected,
        30.0,
        0,
        &mut scheduled,
        |_, _, _| {
            calls += 1;
            Ok(native_cue(2.0).pcm)
        },
    )?;
    assert_eq!(calls, 2); // Far-away cue is never synthesized.
    assert_eq!(scheduled.len(), 1);
    assert_eq!(rejected.len(), 1);
    Ok(())
}

#[test]
fn deferred_tts_fallback_handles_errors_cancellation_and_empty_legacy_results() {
    let legacy: AudioDescriptionBridgeResult =
        serde_json::from_str(r#"{"ok":true,"descriptions":[]}"#).unwrap();
    assert!(legacy.deferred_descriptions.is_empty());
    let mut scheduled = Vec::new();
    recover_deferred_descriptions(None, &[], 0, &[], 10.0, 0, &mut scheduled, |_, _, _| {
        panic!("empty fallback must not synthesize")
    })
    .unwrap();
    let candidate = deferred_test_candidate(1.0);
    let result = recover_deferred_descriptions(None,
        std::slice::from_ref(&candidate),
        0,
        &[],
        10.0,
        0,
        &mut scheduled,
        |_, _, _| Err("temporary failure".into()),
    );
    assert!(result.is_ok());
    assert!(scheduled.is_empty());
    let result = recover_deferred_descriptions(None,
        &[candidate],
        0,
        &[],
        10.0,
        0,
        &mut scheduled,
        |_, _, _| Err("cancelled".into()),
    );
    assert_eq!(result.unwrap_err(), "cancelled");
}

#[test]
fn project_dialogue_overlap_is_opt_in_and_keeps_cue_boundaries() {
    let mut first = test_project_description(1, "One");
    first.source_start_sec = 2.0;
    let mut next = test_project_description(2, "Two");
    next.source_start_sec = 5.0;
    let mut project: AudioDescriptionProject = serde_json::from_value(serde_json::json!({
        "format":"sonarpad-audio-description-project", "version":1,
        "created_at_utc":"", "updated_at_utc":"", "source_path":"film.mp4",
        "output_mp3_path":"film.mp3", "source_duration_sec":20.0, "output_duration_sec":20.0,
        "language":"it", "language_code":"it", "verbosity":"standard", "allow_extended_pauses":false,
        "gemini_model":"test", "tts_engine":"edge", "tts_voice":"voice", "tts_rate":0,
        "tts_pitch":0, "tts_volume":100, "bitrate_kbps":192, "ducking_db":-12.0, "fade_ms":280,
        "protected_intervals":[{"start_sec":0.0,"end_sec":20.0}],
        "descriptions":[first,next], "excluded_descriptions":[]
    })).unwrap();
    assert!(!project.allow_dialogue_overlap);
    assert!(project.user_prompt.is_empty());
    project.user_prompt = "Usa un tono meno formale.".into();
    assert_eq!(project_edit_available_duration(&project, 0).unwrap(), Some(0.0));
    project.allow_dialogue_overlap = true;
    let restored: AudioDescriptionProject = serde_json::from_slice(&serde_json::to_vec(&project).unwrap()).unwrap();
    assert_eq!(restored.user_prompt, project.user_prompt);
    assert!(restored.allow_dialogue_overlap);
    assert_eq!(project_edit_available_duration(&restored, 0).unwrap(), Some(3.0));
    assert_eq!(project_edit_available_duration(&restored, 1).unwrap(), Some(15.0));
    project.allow_dialogue_overlap = false;
    assert_eq!(project_edit_available_duration(&project, 0).unwrap(), Some(0.0));
}
