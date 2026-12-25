use std::{env, fs, process::ExitCode};

fn count_words(content: &str) -> usize {
    let mut total = 0;
    let mut previous = ' ';

    for character in content.chars() {
        if previous.is_whitespace() && !character.is_whitespace() {
            println!("Previous: {}, Char: {}", previous, character);
            total += 1;
        }

        previous = character;
    }

    total
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    if let Some(file_path) = args.get(1) {
        println!("File path obtained: {}", file_path);

        let contents = fs::read_to_string(file_path);

        match contents {
            Ok(data) => {
                let word_count = count_words(&data);
                println!("\nWord Count: {}\n", word_count);

                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("Unable to read file contents: {}", err);
                ExitCode::FAILURE
            }
        }
    } else {
        eprintln!("Error: Please pass a valid file path");
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_single_word() {
        assert_eq!(count_words("hello"), 1);
    }

    #[test]
    fn count_non_english_words() {
        assert_eq!(count_words("go été"), 2);
    }

    #[test]
    fn count_double_spaces() {
        assert_eq!(count_words("  "), 0);
    }

    #[test]
    fn count_empty_string() {
        assert_eq!(count_words(""), 0);
    }

    #[test]
    fn count_text_with_newline() {
        assert_eq!(count_words("butt out bub\n"), 3);
    }
}
