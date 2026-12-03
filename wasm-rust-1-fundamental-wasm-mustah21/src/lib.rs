use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn add_two_numbers(a: i32, b: i32) -> i32 {
    a + b
}

#[wasm_bindgen]
pub fn greet(name: String) -> String {
    format!("Hello, {}!", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    // add_two_numbers tests

    #[test]
    fn test_add_two_numbers_positive_numbers() {
        assert_eq!(add_two_numbers(2, 3), 5);
    }

    #[test]
    fn test_add_two_numbers_negative_numbers() {
        assert_eq!(add_two_numbers(-2, -3), -5);
    }

    #[test]
    fn test_add_two_numbers_mixed_signs() {
        assert_eq!(add_two_numbers(-5, 10), 5);
    }

    #[test]
    fn test_add_two_numbers_zero() {
        assert_eq!(add_two_numbers(0, 0), 0);
    }

    // greet tests

    #[test]
    fn test_greet_name() {
        assert_eq!(greet("Alice".to_string()), "Hello, Alice!");
    }

    #[test]
    fn test_greet_empty_string() {
        assert_eq!(greet("".to_string()), "Hello, !");
    }
}
