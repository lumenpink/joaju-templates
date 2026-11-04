//! Test ensuring CI workflow runs in the official gost-ci-cross container.

#[test]
fn test_ci_workflow_uses_gost_cross_container() {
    let ci_yaml = std::fs::read_to_string(".forgejo/workflows/ci.yml").expect("ci.yml must exist");
    assert!(ci_yaml.contains("gambi.2lp.in/lumen/gost-ci-cross:latest"));
    assert!(ci_yaml.contains("ubuntu-latest"));
    assert!(ci_yaml.contains(r#"token = "Bearer %s""#));
    assert!(
        !ci_yaml.contains("jq "),
        "CI workflow must not use jq command which is missing in CI container"
    );
    assert!(
        !ci_yaml.contains("[registries.lumen]"),
        "CI workflow must not configure duplicate lumen registry"
    );
}
