use craft_audio::{AudioError, CodecId, DECODE_EXTENSIONS, decode};

#[test]
fn reduced_probe_reads_opus_and_vorbis() {
    for (bytes, ext, codec) in [
        (include_bytes!("fixtures/tone.opus").as_slice(), "opus", CodecId::Opus),
        (include_bytes!("fixtures/tone.ogg").as_slice(), "ogg", CodecId::Vorbis),
    ] {
        let (info, audio) = decode(bytes, Some(ext)).expect("supported audio opens and decodes");
        assert_eq!(info.codec, codec);
        assert!(audio.channels[0].iter().any(|sample| sample.abs() > 0.05), "{ext}: expected the recorded tone");
    }
}

#[test]
fn reduced_readers_refuse_aac_and_ac3() {
    let mut failures = Vec::new();
    for (bytes, name) in [
        (include_bytes!("fixtures/tone.m4a").as_slice(), "AAC in M4A"),
        (include_bytes!("fixtures/tone.aac").as_slice(), "ADTS AAC"),
        (include_bytes!("fixtures/tone.ac3").as_slice(), "AC-3"),
        (include_bytes!("fixtures/tone.eac3").as_slice(), "E-AC-3"),
    ] {
        let result = decode(bytes, None);
        if !matches!(result, Err(AudioError::Unsupported(ref message)) if message == "codec not available in this build") {
            failures.push(format!("{name}: {:?}", result.map(|(info, _)| info.codec)));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn reduced_picker_hides_excluded_standalone_extensions() {
    for extension in ["aac", "adts", "ac3", "eac3", "ec3"] {
        assert!(!DECODE_EXTENSIONS.contains(&extension), "picker still advertises {extension}");
    }
    for extension in ["m4a", "flac", "opus"] {
        assert!(DECODE_EXTENSIONS.contains(&extension), "picker dropped {extension}");
    }
}
