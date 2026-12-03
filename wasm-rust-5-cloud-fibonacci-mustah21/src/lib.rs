use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct FibonacciRequest {
    pub count: u32,
}

#[derive(Serialize, Deserialize)]
pub struct FibonacciResponse {
    pub result: u64, // Keep this 64 bit to learn about overflow...
}

#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

/// Processes a JSON Fibonacci request and returns a JSON response.
///
/// The input must be `{"count": n}` with `n` between 1 and 100.
/// Counts above 93 overflow `u64` and return an error.
///
/// # Examples
///
/// ```
/// # use fibonacci_api_lib::process_request;
/// let result = process_request(r#"{"count": 1}"#).unwrap();
/// assert_eq!(result, r#"{"result":1}"#);
/// ```
///
/// ```
/// # use fibonacci_api_lib::process_request;
/// let result = process_request(r#"{"count": 2}"#).unwrap();
/// assert_eq!(result, r#"{"result":1}"#);
/// ```
///
/// ```
/// # use fibonacci_api_lib::process_request;
/// let result = process_request(r#"{"count": 3}"#).unwrap();
/// assert_eq!(result, r#"{"result":2}"#);
/// ```
///
/// ```
/// # use fibonacci_api_lib::process_request;
/// let result = process_request(r#"{"count": 5}"#).unwrap();
/// assert_eq!(result, r#"{"result":5}"#);
/// ```
///
/// ```
/// # use fibonacci_api_lib::process_request;
/// let result = process_request(r#"{"count": 10}"#).unwrap();
/// assert_eq!(result, r#"{"result":55}"#);
/// ```
///
/// ```
/// # use fibonacci_api_lib::process_request;
/// let result = process_request(r#"{"count": 20}"#).unwrap();
/// assert_eq!(result, r#"{"result":6765}"#);
/// ```
///
/// ```
/// # use fibonacci_api_lib::process_request;
/// let result = process_request(r#"{"count": 50}"#).unwrap();
/// assert_eq!(result, r#"{"result":12586269025}"#);
/// ```
///
/// ```
/// # use fibonacci_api_lib::process_request;
/// let result = process_request(r#"{"count": 93}"#).unwrap();
/// assert_eq!(result, r#"{"result":12200160415121876738}"#);
/// ```
///
/// Errors:
///
/// ```
/// # use fibonacci_api_lib::process_request;
/// assert_eq!(
///     process_request(r#"{"count": 0}"#),
///     Err("Count must be at least 1".to_string())
/// );
/// ```
///
/// ```
/// # use fibonacci_api_lib::process_request;
/// assert_eq!(
///     process_request(r#"{"count": 101}"#),
///     Err("Count must be at most 100".to_string())
/// );
/// ```
///
/// ```
/// # use fibonacci_api_lib::process_request;
/// assert_eq!(
///     process_request("not json"),
///     Err("Invalid JSON".to_string())
/// );
/// ```
///
/// ```
/// # use fibonacci_api_lib::process_request;
/// // 100 is within the allowed range but overflows u64
/// assert_eq!(
///     process_request(r#"{"count": 100}"#),
///     Err("Fibonacci value overflowed u64".to_string())
/// );
/// ```
pub fn process_request(json_input: &str) -> Result<String, String> {
    // Parse the JSON input
    let request: FibonacciRequest =
        serde_json::from_str(json_input).map_err(|_| "Invalid JSON".to_string())?;

    // Validate count is within allowed range
    if request.count < 1 {
        return Err("Count must be at least 1".into());
    }

    if request.count > 100 {
        return Err("Count must be at most 100".into());
    }

    // Calculate, returning an error on u64 overflow
    let result = fibonacci_checked(request.count)?;
    let response = FibonacciResponse { result };

    // Serialize response to JSON (cannot fail for this simple struct)
    Ok(serde_json::to_string(&response).expect("response serialization cannot fail"))
}

/// Calculates the nth Fibonacci number.
///
/// Panics if the result does not fit in a `u64` (n > 93).
///
/// # Examples
///
/// ```
/// # use fibonacci_api_lib::fibonacci;
/// assert_eq!(fibonacci(0), 0);
/// ```
///
/// ```
/// # use fibonacci_api_lib::fibonacci;
/// assert_eq!(fibonacci(1), 1);
/// ```
///
/// ```
/// # use fibonacci_api_lib::fibonacci;
/// assert_eq!(fibonacci(2), 1);
/// ```
///
/// ```
/// # use fibonacci_api_lib::fibonacci;
/// assert_eq!(fibonacci(10), 55);
/// ```
///
/// ```
/// # use fibonacci_api_lib::fibonacci;
/// assert_eq!(fibonacci(50), 12586269025);
/// ```
pub fn fibonacci(n: u32) -> u64 {
    fibonacci_checked(n).expect("Fibonacci value overflowed u64")
}

fn fibonacci_checked(n: u32) -> Result<u64, String> {
    match n {
        0 => Ok(0),
        1 | 2 => Ok(1),
        _ => {
            let mut previous = 1u64;
            let mut current = 1u64;

            for _ in 3..=n {
                let next = previous
                    .checked_add(current)
                    .ok_or_else(|| "Fibonacci value overflowed u64".to_string())?;
                previous = current;
                current = next;
            }

            Ok(current)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fibonacci_zero() {
        assert_eq!(fibonacci(0), 0);
    }

    #[test]
    fn test_fibonacci_one() {
        assert_eq!(fibonacci(1), 1);
    }

    #[test]
    fn test_fibonacci_two() {
        assert_eq!(fibonacci(2), 1);
    }

    #[test]
    fn test_fibonacci_three() {
        assert_eq!(fibonacci(3), 2);
    }

    #[test]
    fn test_fibonacci_value_50() {
        assert_eq!(fibonacci(50), 12586269025);
    }

    #[test]
    fn test_fibonacci_max_u64() {
        assert_eq!(fibonacci(93), 12200160415121876738);
    }

    #[test]
    #[should_panic(expected = "Fibonacci value overflowed u64")]
    fn test_fibonacci_overflow_panics() {
        fibonacci(94);
    }

    #[test]
    fn test_fibonacci_checked_values() {
        assert_eq!(fibonacci_checked(0), Ok(0));
        assert_eq!(fibonacci_checked(1), Ok(1));
        assert_eq!(fibonacci_checked(2), Ok(1));
        assert_eq!(fibonacci_checked(10), Ok(55));
    }

    #[test]
    fn test_fibonacci_checked_overflow() {
        assert_eq!(
            fibonacci_checked(94),
            Err("Fibonacci value overflowed u64".to_string())
        );
    }

    #[test]
    fn test_process_request_valid() {
        let result = process_request(r#"{"count":10}"#).unwrap();
        assert_eq!(result, r#"{"result":55}"#);
    }

    #[test]
    fn test_process_request_invalid_json() {
        assert_eq!(
            process_request("invalid json"),
            Err("Invalid JSON".to_string())
        );
    }

    #[test]
    fn test_process_request_count_zero() {
        assert_eq!(
            process_request(r#"{"count":0}"#),
            Err("Count must be at least 1".to_string())
        );
    }

    #[test]
    fn test_process_request_count_above_limit() {
        assert_eq!(
            process_request(r#"{"count":101}"#),
            Err("Count must be at most 100".to_string())
        );
    }

    #[test]
    fn test_process_request_precisely_at_limit() {
        let input = r#"{"count": 100}"#;
        let result = process_request(input);
        // Should overflow, so error is expected
        assert!(result.is_err());
    }

    #[test]
    fn test_response_serialization() {
        let response = FibonacciResponse { result: 55 };
        assert_eq!(
            serde_json::to_string(&response).unwrap(),
            r#"{"result":55}"#
        );
    }

    #[test]
    fn test_error_response_serialization() {
        let response = ErrorResponse {
            error: "test error".to_string(),
        };
        assert_eq!(
            serde_json::to_string(&response).unwrap(),
            r#"{"error":"test error"}"#
        );
    }
}
