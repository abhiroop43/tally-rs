use std::{env, fs, process::ExitCode};

fn count_words(content: &str) -> usize {
    let mut total = 0;
    let mut previous = char::MAX;

    for character in content.chars() {
        if (previous.is_whitespace() || previous == char::MAX)
            && (character.is_ascii_alphabetic()
                || character.is_ascii_digit()
                || character.is_ascii_punctuation())
        {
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
