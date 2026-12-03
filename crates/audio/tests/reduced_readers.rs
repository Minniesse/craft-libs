#[cfg(feature = "symphonia-core")]
use craft_audio::CodecId;
use craft_audio::{AudioError, DECODE_EXTENSIONS, decode};

#[cfg(feature = "symphonia-core")]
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
fn reduced_readers_refuse_raw_aac_and_dolby() {
    let mut failures = Vec::new();
    for (bytes, name) in [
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

#[cfg(feature = "symphonia-core")]
#[test]
fn reduced_readers_refuse_container_aac_and_dolby() {
    let mut failures = Vec::new();
    for (bytes, name) in [
        (include_bytes!("fixtures/tone.m4a").as_slice(), "AAC in M4A"),
        (include_bytes!("fixtures/tone-ac3.mka").as_slice(), "AC-3 in Matroska"),
        (include_bytes!("fixtures/tone-eac3.mka").as_slice(), "E-AC-3 in Matroska"),
        (include_bytes!("fixtures/tone-ac3.mov").as_slice(), "AC-3 in MOV"),
        (include_bytes!("fixtures/tone-eac3.mp4").as_slice(), "E-AC-3 in MP4"),
    ] {
        let result = decode(bytes, None);
        if !matches!(result, Err(AudioError::Unsupported(ref message)) if message == "codec not available in this build") {
            failures.push(format!("{name}: {:?}", result.map(|(info, _)| info.codec)));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(feature = "symphonia-core")]
#[test]
fn misleading_audio_sync_prefixes_do_not_hide_vorbis() {
    let vorbis = include_bytes!("fixtures/tone.ogg");
    let (_, expected) = decode(vorbis, None).expect("original Vorbis");
    let mut failures = Vec::new();
    let cases: [(&[u8], &str); 4] = [
        (&[0x0b, 0x77, 0xff, 0xff], "invalid Dolby header"),
        (&[0xff, 0xf1, 0xff, 0xff], "invalid ADTS header"),
        (&[0x0b, 0x77, 0, 0, 0, 0x40, 0x40, 0], "complete AC-3 candidate"),
        (&[0xff, 0xf1, 0x50, 0x80, 0x06, 0x1f, 0xfc, 0], "complete ADTS candidate"),
    ];
    for (prefix, name) in cases {
        let bytes = [prefix, vorbis].concat();
        match decode(&bytes, None) {
            Ok((info, actual)) => {
                assert_eq!(info.codec, CodecId::Vorbis);
                assert_eq!(actual.channels, expected.channels);
            }
            Err(error) => failures.push(format!("{name}: {error}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn reduced_picker_hides_excluded_standalone_extensions() {
    for extension in ["aac", "adts", "ac3", "eac3", "ec3"] {
        assert!(!DECODE_EXTENSIONS.contains(&extension), "picker still advertises {extension}");
    }
    for extension in ["m4a", "opus"] {
        assert!(DECODE_EXTENSIONS.contains(&extension), "picker dropped {extension}");
    }
    assert_eq!(DECODE_EXTENSIONS.contains(&"flac"), cfg!(feature = "symphonia-core"));
}
