//! The engine-only `octet_length(s)` byte-length function: callable in every
//! build, never listed by `SHOW FUNCTIONS` (ADR-0542; ADR-0811).

use crate::common;

use common::{connection, err_text, row, rows};

#[test]
fn octet_length_counts_bytes_not_characters() {
    let mut conn = connection();
    let row = row(
        &mut conn,
        "RETURN octet_length('abc') AS ascii, octet_length('é') AS accent, \
         octet_length(null) AS n",
    );
    assert_eq!(row[0].as_int(), Some(3));
    assert_eq!(row[1].as_int(), Some(2));
    assert!(row[2].is_null());
}

#[test]
fn octet_length_rejects_a_non_string_and_a_wrong_arity() {
    let mut conn = connection();
    let error = err_text(conn.query("RETURN octet_length(1)"));
    assert!(error.contains("octet_length() needs a string"), "{error}");
    let error = err_text(conn.query("RETURN octet_length('a', 'b')"));
    assert!(error.contains("InvalidNumberOfArguments"), "{error}");
}

#[test]
fn show_functions_lists_no_octet_length_row() {
    let mut conn = connection();
    let listed: Vec<String> = rows(&mut conn, "SHOW FUNCTIONS YIELD name RETURN name")
        .iter()
        .map(|row| {
            row[0]
                .as_string()
                .expect("string name")
                .to_ascii_lowercase()
        })
        .collect();
    assert!(listed.iter().any(|name| name == "coll.sort"), "control row");
    assert!(
        !listed.iter().any(|name| name == "octet_length"),
        "octet_length is unlisted"
    );
}
