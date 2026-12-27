//! Beta B1 integration tests covering AudioQuality tier ranking, shuffle styles,
//! smart crossfade preservation, A-B Repeat lifecycle, and session persistence/undo.

use super::*;
use mystify_core::catalog::{AlbumRef, ArtistRef, Track};
use mystify_core::spclient::AudioQuality;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn mk_track(id: &str, artist: &str, album: &str, disc: u32, num: u32, dur_ms: u64) -> Track {
    Track {
        uri: format!("spotify:track:{id}"),
        title: format!("Track {id}"),
        artists: vec![ArtistRef {
            uri: format!("spotify:artist:{artist}"),
            name: artist.into(),
        }],
        artist_names: artist.into(),
        album: Some(AlbumRef {
            uri: format!("spotify:album:{album}"),
            name: album.into(),
        }),
        duration_ms: dur_ms,
        playable: true,
        track_number: num,
        disc_number: disc,
        ..Default::default()
    }
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("mystify-b1-{label}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn audio_quality_ranks_flac24_above_flac_and_ogg() {
    assert_eq!(AudioQuality::Lossless.rank(22), Some(0)); // FLAC 24-bit
    assert_eq!(AudioQuality::Lossless.rank(16), Some(1)); // FLAC 16-bit
    assert_eq!(AudioQuality::Lossless.rank(2), Some(2));  // Ogg 320
    assert_eq!(AudioQuality::Lossless.rank(1), Some(3));  // Ogg 160
    assert_eq!(AudioQuality::Lossless.rank(0), Some(4));  // Ogg 96

    assert_eq!(AudioQuality::VeryHigh.rank(22), None);
    assert_eq!(AudioQuality::VeryHigh.rank(16), None);
    assert_eq!(AudioQuality::VeryHigh.rank(2), Some(0));
    assert_eq!(AudioQuality::High.rank(1), Some(0));
    assert_eq!(AudioQuality::Normal.rank(0), Some(0));
    assert_eq!(AudioQuality::Low.rank(0), Some(0));
}

#[test]
fn shuffle_modes_balanced_fresh_and_per_playlist_memory() {
    // Balanced separates consecutive tracks from the same artist.
    let mut tracks = Vec::new();
    for i in 0..4 {
        tracks.push(mk_track(&format!("a{i}"), "alpha", "al1", 1, i + 1, 180_000));
        tracks.push(mk_track(&format!("b{i}"), "beta", "al2", 1, i + 1, 180_000));
        tracks.push(mk_track(&format!("c{i}"), "gamma", "al3", 1, i + 1, 180_000));
    }
    let mut q = QueueModel::new();
    q.set_shuffle_mode(ShuffleMode::Balanced);
    q.set_context("Mix".into(), "spotify:playlist:mix1".into(), tracks.clone(), 0);
    q.set_shuffle(true);
    assert_eq!(q.shuffle_order.len(), tracks.len());
    for pair in q.shuffle_order.windows(2) {
        let a0 = &tracks[pair[0]].artists[0].uri;
        let a1 = &tracks[pair[1]].artists[0].uri;
        assert_ne!(a0, a1, "Balanced shuffle placed same artist consecutively");
    }

    // Fresh pushes recently played URIs toward the end of the shuffle order.
    q.set_shuffle_mode(ShuffleMode::Fresh);
    q.listening.set_recent(vec!["spotify:track:a1".into(), "spotify:track:b1".into()]);
    q.reset_shuffle(0);
    let tail_two: Vec<_> = q.shuffle_order[q.shuffle_order.len() - 2..]
        .iter()
        .map(|&i| tracks[i].uri.as_str())
        .collect();
    assert!(tail_two.contains(&"spotify:track:a1"));
    assert!(tail_two.contains(&"spotify:track:b1"));

    // Per-playlist shuffle memory persists while albums default to shuffle = false.
    let pl1 = "spotify:playlist:saved_on".to_string();
    let pl2 = "spotify:playlist:saved_off".to_string();
    q.set_context("P1".into(), pl1.clone(), tracks.clone(), 0);
    q.set_shuffle(true);
    q.set_context("P2".into(), pl2.clone(), tracks.clone(), 0);
    q.set_shuffle(false);
    q.set_context("Album".into(), "spotify:album:alb1".into(), tracks.clone(), 0);
    assert!(!q.shuffle);
    q.set_context("P1".into(), pl1, tracks.clone(), 0);
    assert!(q.shuffle);
    q.set_context("P2".into(), pl2, tracks, 0);
    assert!(!q.shuffle);
}

#[test]
fn smart_crossfade_preserves_album_order_and_skips_episodes() {
    let mut q = QueueModel::new();
    q.crossfade_ms = 4000;
    q.gapless = true;
    q.listening.smart_crossfade = true;

    let t1 = mk_track("1", "a", "alb", 1, 1, 180_000);
    let t2 = mk_track("2", "a", "alb", 1, 2, 180_000);
    let t3 = mk_track("3", "b", "other", 1, 1, 180_000);
    q.set_context("Playlist".into(), "spotify:playlist:p".into(), vec![t1.clone(), t2.clone(), t3.clone()], 0);

    // Consecutive same-album tracks preserve gapless transition (length_ms == 0).
    let (_, tr12) = q.next_transition(&t1).expect("expected album transition");
    assert!(tr12.is_gapless(), "expected gapless preservation for consecutive album tracks");

    // Different albums crossfade for 4000ms.
    q.context_index = 1;
    let (_, tr23) = q.next_transition(&t2).expect("expected crossfade transition");
    assert_eq!(tr23.length_ms, 4000);

    // Podcast episodes must never crossfade.
    let mut ep = mk_track("ep1", "host", "show", 1, 1, 300_000);
    ep.uri = "spotify:episode:ep1".into();
    q.set_context("Shows".into(), "spotify:playlist:shows".into(), vec![ep.clone(), t3], 0);
    if let Some((_, tr_ep)) = q.next_transition(&ep) {
        assert!(tr_ep.is_gapless(), "episodes must not crossfade");
    }
}

#[test]
fn ab_repeat_state_machine_enforces_gap_and_bounds() {
    let mut ab = AbRepeat::default();
    assert!(!ab.apply(AbRepeatAction::SetEnd, 2000, 10_000));
    assert!(ab.apply(AbRepeatAction::SetStart, 2000, 10_000));
    assert!(!ab.apply(AbRepeatAction::SetEnd, 2000 + MIN_AB_GAP_MS - 1, 10_000));
    assert!(ab.apply(AbRepeatAction::SetEnd, 5000, 10_000));
    assert_eq!(ab.bounds(), Some((2000, 5000)));
    assert_eq!(ab.loop_target(4999, 10_000, true, false), None);
    assert_eq!(ab.loop_target(5000, 10_000, true, false), Some(2000));
    assert_eq!(ab.loop_target(3000, 10_000, true, true), Some(2000));
    assert_eq!(ab.seek_target(1000), 2000);
    assert_eq!(ab.seek_target(6000), 2000);
    assert_eq!(ab.seek_target(3500), 3500);
    assert!(ab.apply(AbRepeatAction::Clear, 0, 0));
    assert_eq!(ab.seek_target(6000), 6000);
}

#[test]
fn sessions_persist_undo_and_survive_corrupted_json() {
    let dir = temp_dir("sessions");
    let session_file = dir.join("sessions-test.json");
    let shared = Arc::new(Mutex::new(Arc::new(PlayerState::default())));
    let (tx, rx) = mpsc::channel();
    let eq = Arc::new(EqShared::new());
    let loader = Loader::new(
        ApiClient::new("test-token"),
        AudioCache::new(dir.join("cache"), 16 * 1024 * 1024),
    )
    .unwrap();
    let mut engine = Engine::new(
        shared.clone(),
        rx,
        loader,
        AudioCache::new(dir.join("cache"), 16 * 1024 * 1024),
        eq,
    );
    engine.set_session_file(Some(session_file.clone()));

    let tracks_a = vec![
        mk_track("1", "a", "al", 1, 1, 180_000),
        mk_track("2", "b", "al", 1, 2, 180_000),
    ];
    let tracks_b = vec![mk_track("3", "c", "al2", 1, 1, 200_000)];
    engine.queue.set_context("List A".into(), "spotify:playlist:a".into(), tracks_a.clone(), 0);
    engine.state.now_playing = Some(tracks_a[0].clone());
    engine.state.position_ms = 12_345;
    engine.leave_context();
    assert_eq!(engine.state.sessions.len(), 1);
    assert_eq!(engine.state.sessions[0].label, "List A");

    engine.queue.set_context("List B".into(), "spotify:playlist:b".into(), tracks_b, 0);
    assert!(engine.undo());
    assert_eq!(engine.queue.context_label, "List A");
    assert_eq!(engine.pending_seek, Some(12_345));

    // Persist and clear.
    engine.clear_sessions();
    assert!(engine.state.sessions.is_empty());
    drop(engine);
    drop(tx);

    // Corrupted JSON must load cleanly as empty without panicking.
    std::fs::write(&session_file, "{not valid json!!!").unwrap();
    let (tx2, rx2) = mpsc::channel();
    let loader2 = Loader::new(
        ApiClient::new("test-token"),
        AudioCache::new(dir.join("cache2"), 16 * 1024 * 1024),
    )
    .unwrap();
    let mut engine2 = Engine::new(
        shared,
        rx2,
        loader2,
        AudioCache::new(dir.join("cache2"), 16 * 1024 * 1024),
        Arc::new(EqShared::new()),
    );
    engine2.set_session_file(Some(session_file.clone()));
    assert!(engine2.state.sessions.is_empty());
    drop(engine2);
    drop(tx2);

    let _ = std::fs::remove_dir_all(&dir);
}
