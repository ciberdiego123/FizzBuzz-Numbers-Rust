use crate::converter::convert;

/// Builds the FizzBuzz text for a range of numbers, both ends included.
pub fn generate(start: u32, end: u32) -> String {
    (start..=end).map(convert).collect()
}

#[cfg(test)]
mod tests {
    use super::generate;

    #[test]
    fn one_to_five() {
        assert_eq!(generate(1, 5), "12Fizz4Buzz");
    }

    #[test]
    fn one_to_ten() {
        assert_eq!(generate(1, 10), "12Fizz4BuzzFizz78FizzBuzz");
    }

    #[test]
    fn one_to_one_hundred() {
        // The file has one value per line; the generated text has no separators
        let expected: String = include_str!("../resources/fizzbuzz100.txt")
            .split_whitespace()
            .collect();
        assert_eq!(generate(1, 100), expected);
    }
}
