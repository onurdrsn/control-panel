/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/helper/build.rs                                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Publisher, product and version shown in the properties of the   */
/*            Windows executable. The publisher is the                        */
/*                                                                            */
/* ************************************************************************** */

//! Publisher, product and version shown in the properties of the Windows executable. The publisher is the
//! repository variable `MSIX_PUBLISHER_NAME`; a build without it (your own computer) names nobody.

fn main() {
    const VAR: &str = "MSIX_PUBLISHER_NAME";
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed={VAR}");
    let publisher = std::env::var(VAR).unwrap_or_default();
    if publisher.is_empty() || std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set("CompanyName", &publisher)
        .set("LegalCopyright", &format!("© {publisher}"))
        .set("ProductName", "Security Manager")
        .set("FileDescription", "Security Manager Helper")
        .set("OriginalFilename", "control-panel-helper.exe");
    res.compile().expect("Windows version resource");
}
