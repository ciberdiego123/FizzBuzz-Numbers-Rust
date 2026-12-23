/// Applies the FizzBuzz rules to a single number.
pub fn convert(number: u32) -> String {
    let is_fizz = is_multiple_of_or_contains(number, 3);
    let is_buzz = is_multiple_of_or_contains(number, 5);
    match (is_fizz, is_buzz) {
        (true, true) => "FizzBuzz".to_string(),
        (true, false) => "Fizz".to_string(),
        (false, true) => "Buzz".to_string(),
        (false, false) => number.to_string(),
    }
}

fn is_multiple_of_or_contains(number: u32, digit: u8) -> bool {
    let digit_char = char::from(b'0' + digit);
    number.is_multiple_of(digit.into()) || number.to_string().contains(digit_char)
}

#[cfg(test)]
mod tests {
    use super::convert;

    #[test]
    fn other_numbers_are_unchanged() {
        assert_eq!(convert(1), "1");
        assert_eq!(convert(2), "2");
    }

    #[test]
    fn multiples_of_three_are_fizz() {
        assert_eq!(convert(3), "Fizz");
    }

    #[test]
    fn numbers_containing_three_are_fizz() {
        assert_eq!(convert(13), "Fizz");
    }

    #[test]
    fn multiples_of_five_are_buzz() {
        assert_eq!(convert(5), "Buzz");
        assert_eq!(convert(50), "Buzz");
    }

    #[test]
    fn numbers_containing_five_are_buzz() {
        assert_eq!(convert(52), "Buzz");
    }

    #[test]
    fn numbers_matching_both_rules_are_fizzbuzz() {
        assert_eq!(convert(15), "FizzBuzz");
        assert_eq!(convert(30), "FizzBuzz");
        assert_eq!(convert(35), "FizzBuzz");
        assert_eq!(convert(51), "FizzBuzz");
    }
}
