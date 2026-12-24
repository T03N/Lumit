#![allow(clippy::unwrap_used)]

use std::sync::Barrier;

#[test]
fn every_thread_that_opens_the_card_at_once_gets_it() {
    let together = Barrier::new(8);
    let opened: Vec<bool> = std::thread::scope(|threads| {
        let open: Vec<_> = (0..8)
            .map(|_| {
                threads.spawn(|| {
                    together.wait();
                    lumit_gpu::GpuContext::headless().is_ok()
                })
            })
            .collect();
        open.into_iter().map(|t| t.join().unwrap()).collect()
    });
    if opened.iter().all(|o| !o) {
        lumit_gpu::no_adapter();
        return;
    }
    assert!(opened.iter().all(|o| *o), "{opened:?}");
}
