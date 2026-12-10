use std::{env, path::PathBuf};

fn main() {
    // Important: only homogeneous flash organizations are currently supported.
    // Trying to restrict the storage size to the subset of homogeneous flash would not work as it
    // could be pushed out of it by a large enough binary.
    let (storage_size_total, flash_page_size) = if is_in_current_contexts(&[
        "nrf52",
        "nrf5340-app",
        "nrf5340-net",
        "nrf91",
        "rp",
        "stm32f303cb",
        "stm32f303re",
        "stm32g431rb",
        "stm32h753zi",
        "stm32h755zi",
        "stm32l475vg",
        "stm32u073kc",
        "stm32u083mc",
        "stm32u585ai",
        "stm32wb55rg",
        "stm32wba65ri",
        "stm32wle5jc",
    ]) {
        let page_size =
            ariel_os_utils::u32_from_env!("CHIP_NVM_PAGE_SIZE_BYTES", "NVM page size (in bytes)");
        (2 * page_size, page_size)
    } else if !is_in_current_contexts(&["ariel-os"]) {
        // Dummy value for platform-independent tooling.
        (2, 1)
    } else {
        panic!("MCU not supported");
    };

    // `sequential-storage` needs at least two flash pages.
    assert!(storage_size_total / flash_page_size >= 2);

    // Put the linker script somewhere the linker can find it
    let out = &PathBuf::from(env::var_os("OUT_DIR").unwrap());

    let mut storage_template = std::fs::read_to_string("storage.ld.in").unwrap();
    storage_template = storage_template.replace("${ALIGNMENT}", &format!("{flash_page_size}"));
    storage_template = storage_template.replace("${SIZE}", &format!("{storage_size_total}"));

    std::fs::write(out.join("storage.x"), &storage_template).unwrap();

    println!("cargo:rerun-if-env-changed=CARGO_CFG_CONTEXT");
    println!("cargo:rerun-if-changed=storage.ld.in");
    println!("cargo:rustc-link-search={}", out.display());
}

/// Returns whether any of the current `cfg` contexts is one of the given contexts.
fn is_in_current_contexts(contexts: &[&str]) -> bool {
    let Ok(context_var) = std::env::var("CARGO_CFG_CONTEXT") else {
        return false;
    };

    // Contexts cannot include commas.
    context_var.split(',').any(|c| contexts.contains(&c))
}
