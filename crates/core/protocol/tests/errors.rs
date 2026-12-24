use protocol::ErrorCode;

#[test]
fn codes_are_stable_and_match_the_json() {
    let lines: Vec<String> = ErrorCode::ALL
        .iter()
        .map(|code| {
            let json = serde_json::to_string(code).unwrap();
            assert_eq!(json, format!("\"{}\"", code.as_str()));
            assert_eq!(serde_json::from_str::<ErrorCode>(&json).unwrap(), *code);
            code.to_string()
        })
        .collect();
    insta::assert_snapshot!(lines.join("\n"));
}
