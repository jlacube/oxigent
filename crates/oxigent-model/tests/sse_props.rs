//! SSE parser property tests (C001-NFR-009, C001-DOD-024; C001-T-013): 10 000 malformed streams
//! never make the parser panic, and chunk boundaries never change the events.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use oxigent_model::sse::{SseEvent, SseParser};
use proptest::prelude::*;

/// Bytes biased towards the characters that matter to the parser.
fn stream() -> impl Strategy<Value = Vec<u8>> {
    let byte = prop_oneof![
        3 => any::<u8>(),
        2 => prop::sample::select(vec![b'\n', b'\r', b':', b' ']),
        1 => prop::sample::select(b"event data id retry {}\"".to_vec()),
    ];
    prop::collection::vec(byte, 0..400)
}

fn parse(input: &[u8], cuts: &[usize]) -> Vec<SseEvent> {
    let mut parser = SseParser::new();
    let mut events = Vec::new();
    let mut start = 0;
    for &cut in cuts {
        let cut = cut.min(input.len()).max(start);
        events.extend(parser.push(&input[start..cut]));
        start = cut;
    }
    events.extend(parser.push(&input[start..]));
    parser.finish();
    events
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    #[test]
    fn malformed_streams_never_panic_and_chunking_is_irrelevant(
        input in stream(),
        mut cuts in prop::collection::vec(0usize..400, 0..8),
    ) {
        cuts.sort_unstable();
        let whole = parse(&input, &[]);
        let chunked = parse(&input, &cuts);
        prop_assert_eq!(&whole, &chunked);
        for event in whole {
            // Converting never panics either; non-JSON data is an error value.
            let _ = event.into_raw();
        }
    }
}
