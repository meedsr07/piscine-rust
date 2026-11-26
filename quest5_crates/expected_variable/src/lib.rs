use convert_case::{Case, Casing};
use edit_distance::edit_distance;

pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
    if compared.is_empty() || expected.is_empty() || compared.contains(' ') || compared.contains('-'){
        return None;
    }

    let compared_lower = compared.to_lowercase();
    let is_snake = compared_lower == compared.to_case(Case::Snake);
    let is_camel = compared_lower == compared.to_case(Case::Camel).to_lowercase();

    if !is_snake && !is_camel {
        return None;
    }

    let dist = edit_distance(&compared_lower, &expected.to_lowercase());

    if dist >= expected.len() {
        return None;
    }

    let alikeness =
        (((expected.len() - dist) as f64 / expected.len() as f64) * 100.0).round() as usize;

    if alikeness > 50 {
        Some(format!("{}%", alikeness))
    } else {
        None
    }
}