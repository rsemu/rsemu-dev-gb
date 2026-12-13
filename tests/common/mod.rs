//! Build the catalog of families these integration tests use.

use rsemu_core::machine::Catalog;

pub(crate) fn catalog() -> Catalog {
    let mut c = Catalog::new();
    #[cfg(feature = "cpu-sm83")]
    rsemu_cpu_sm83::register(&mut c).expect("the test families compose");
    rsemu_dev_gb::register(&mut c).expect("the test families compose");
    c
}
