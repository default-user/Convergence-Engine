//! Pack: assembly and management of convergence packs.
//!
//! A pack is a collection of CPACKs organized by layer priority.
//! The pack crate loads CPACK files from disk, validates them,
//! resolves layer ordering, and produces a merged configuration.
//!
//! # Invariants
//! - Packs are loaded in layer priority order (general < style < project < task).
//! - Higher priority layers override lower priority settings.
//! - Invalid CPACKs cause fail-closed rejection of the entire pack.
//!
//! # Corpus Reference
//! - Origin: knowledge/packs/ directory structure (commit 1b4e5cf)
//! - Origin: dpack_core crate (commit 1b4e5cf)

pub mod loader;

pub use loader::{PackBundle, PackError, PackLoader};

#[cfg(test)]
mod tests {
    use super::*;
    use convergence_cpack::CpackLayer;

    #[test]
    fn pack_loader_sorts_by_priority() {
        let mut bundle = PackBundle::new();
        bundle.add_layer(CpackLayer::Task, 90);
        bundle.add_layer(CpackLayer::General, 10);
        bundle.add_layer(CpackLayer::Project, 50);

        let sorted = bundle.sorted_layers();
        assert_eq!(sorted[0].0, CpackLayer::General);
        assert_eq!(sorted[1].0, CpackLayer::Project);
        assert_eq!(sorted[2].0, CpackLayer::Task);
    }

    #[test]
    fn pack_bundle_merge_order() {
        let mut bundle = PackBundle::new();
        bundle.add_layer(CpackLayer::General, 10);
        bundle.add_layer(CpackLayer::Style, 30);
        bundle.add_layer(CpackLayer::Task, 90);

        // Task layer should be last (highest priority, applied last).
        let sorted = bundle.sorted_layers();
        assert_eq!(sorted.last().unwrap().0, CpackLayer::Task);
    }
}
