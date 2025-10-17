use colored::*;
use std::{io, vec};

#[derive(Debug)]
pub struct Book {
    name: String,
    author: String,
    available: bool, 
}

impl Book {
fn new(name: &str, author:&str) -> Self{
    Self {
        name: name.to_string(),
        author: author.to_string(),
        available: true,
    }
}
}

#[derive(Debug)]
struct Library {
    books: Vec<Book>,
}

impl Library {
    fn new_library() -> Self{
        Self { 
            books: vec![
                Book::new("Gifted Hands", "Ben Carson"),
                Book::new("The Lost City", "George Ken"),
                Book::new("Inferno", "Mike Zink"),
            ] 
        }
    }

    ////////// Here `self`` refers to the entire `Library` struct. 

    fn add_book(&mut self, name: &str, author: &str) {
        let book = Book::new(name, author);
        self.books.push(book);
    }

    fn borrow_fn(&mut self, name: &str){
        for book in &mut self.books{
            if book.name.eq_ignore_ascii_case(name) {
                if book.available == true{
                    book.available = false;
                    println!("You borrowed {}", book.name);
                }else {
                    println!("{} is already borrowed", book.name);
                }
                return;
            }
        }
        println!("{} is not found in library", name);
    }

    fn return_book(&mut self, name: &str) {
        let mut condition = false;

        for book in &mut self.books{
            if book.name.eq_ignore_ascii_case(name) {
                if book.available == false{
                    book.available = true;
                    println!("You returned {}", book.name);
                }else {
                    book.available = true;
                    println!("{}", format!("{} was not borrowed", book.name).yellow());
                }
                condition = true;
                break;
            }
        }

        if !condition{
            println!("{}", format!("'{}' not found in library", name).red());
        }
    }
    
    fn list_books(&self) {
        println!("");
        println!("=========");
        println!("-----Library Collection-----");
        if self.books.is_empty(){
            println!("Library is empty");
        }else {
            for i in self.books.iter(){
                if i.available == false{
                    println!("{}", format!("{}:- {}", i.name, i.author).black());
                }
    
                if i.available == true{
                    println!("{}",format!("{}:- {}", i.name.white(), i.author.white()));
                }
            }
        }
        println!("===============")

    }

}

fn main() {
    let mut library = Library::new_library();

    println!("");
    println!("--Choose option--");

    loop{
        println!("");
        println!("1: Add Book");
        println!("2: Borrow Book");
        println!("3: Return Book");
        println!("4: List Books");

        let mut choice_input = String::new();
        io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
        let choice_input = choice_input.trim();

        match choice_input{
            "1" => {
                let (title, author) = get_book_details();
                library.add_book(&title, &author);
            }

            "2" => {
                let title = get_input("Enter the title of the book to borrow");
                library.borrow_fn(&title);
            }

            "3" => {
                let title = get_input("Enter the title of the book to return:");
                library.return_book(&title);
            }

            "4" => {
                library.list_books();
            }

            "5" => {
                println!("Exiting program. Goodbye!");
                break;
            }
            _ => println!("{}",format!("Invalid choice, try again.").red()),
        }
    }
    
}

fn get_book_details() -> (String, String) {
    let title = get_input("Enter book title"); 
    let author = get_input("Enter book author"); 
    (title, author)
}

fn get_input(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read this line");
    input.trim().to_string()
}


