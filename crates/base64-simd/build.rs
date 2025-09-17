fn main() {
    println!("cargo:rustc-check-cfg=cfg(vsimd_dump_symbols)");
    println!("cargo:rustc-check-cfg=cfg(target_is_nanvix)");
    
    // Check if we're compiling for nanvix target
    if std::env::var("TARGET").unwrap_or_default().contains("nanvix") {
        println!("cargo:rustc-cfg=target_is_nanvix");
    }
}
