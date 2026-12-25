//! Checks of the web page source against the package metadata.

#[test]
fn page_links_the_repository_of_the_package() {
    let page = include_str!("../www/src/App.tsx");
    let source = page.lines().find_map(|line| {
        let link = line.trim().strip_prefix("<a href=\"")?;
        link.split_once("\">Source</a>").map(|(address, _)| address)
    });
    assert_eq!(source, Some(env!("CARGO_PKG_REPOSITORY")));
}
