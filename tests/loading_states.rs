#![cfg(feature = "ssr")]

use leptos::prelude::*;
use merzah::components::skeleton::{cards, prayers, progress, row};

#[test]
fn skeletons_announce_status_and_respect_reduced_motion() {
    for html in [
        cards("Loading events", "grid", 2, false).to_html(),
        row("Loading recommendations", true).to_html(),
        progress().to_html(),
        prayers().to_html(),
    ] {
        assert!(html.contains("role=\"status\""));
        assert!(html.contains("sr-only"));
        assert!(html.contains("motion-safe:animate-pulse"));
    }
}

#[test]
fn event_and_image_placeholders_match_their_sections() {
    let events = cards("Loading events", "grid", 2, false).to_html();
    assert_eq!(events.matches("aria-hidden=\"true\"").count(), 2);
    assert!(!events.contains("h-36"));
    let images = row("Loading recommendations", true).to_html();
    assert_eq!(images.matches("h-36").count(), 4);
}
