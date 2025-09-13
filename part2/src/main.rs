// you'll need these two imports to read input form the user
use std::io;
use std::io::Write;

fn main() {
    let correct_word = "lobsterr";
    let correct_chars: Vec<char> = correct_word.chars().collect();

    let mut guesses = 5;
    let mut guessed_letters: Vec<char> = Vec::new();
    let mut board: Vec<char> = vec!['-'; correct_chars.len()];

    println!("Welcome to the game!");

    while guesses > 0 {
        println!("The word so far is {}", board.iter().collect::<String>());
        println!("You have {} guesses left", guesses);

        // Prompt
        print!("Please guess a letter: ");
        io::stdout().flush().expect("Error flushing stdout.");

        let mut guess = String::new();
        io::stdin().read_line(&mut guess).expect("Error reading line.");
        let guess_char = match guess.trim().chars().next() {
            Some(c) => c.to_ascii_lowercase(),
            None => {
                println!("The String is empty.");
                continue;
            }
        };

        
        if guessed_letters.contains(&guess_char) {
            println!("You already guessed '{}'", guess_char);
            continue;
        }
        guessed_letters.push(guess_char);

        
        let mut hit = false;
        for (i, &ch) in correct_chars.iter().enumerate() {
            if ch == guess_char {
                board[i] = ch;
                hit = true;
            }
        }

        if !hit {
            println!("Sorry, that letter is not in the word");
            guesses -= 1;
        }

        
        if board == correct_chars {
            println!("Congratulations, you guessed the secret word: {}!", correct_word);
            return;
        }
    }

    println!("Sorry, you ran out of guesses!");

}

