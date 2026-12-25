use std::{env, fs, process::ExitCode};

struct Stats {
    line: usize,
    bytes: usize,
}

fn count_words(content: &str) -> usize {
    content.split_whitespace().count()
}

fn count_stats(text: &str) -> Stats {
    let mut result = Stats { line: 0, bytes: 0 };
    result.line = text.split('\n').count();
    result.bytes = text.to_string().len();

    result
}

fn get_file_name(path: &str) -> Option<&str> {
    path.split('\u{2f}').next_back()
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    if let Some(file_path) = args.get(1) {
        let contents = fs::read_to_string(file_path);

        match contents {
            Ok(data) => {
                let word_count = count_words(&data);
                let stat = count_stats(&data);
                let file_name = get_file_name(file_path).unwrap_or_default();

                println!(
                    "\n{} lines, {} words, {} bytes {}\n",
                    stat.line, word_count, stat.bytes, file_name
                );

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
