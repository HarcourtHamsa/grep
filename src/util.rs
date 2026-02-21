use crate::database::Database;

enum Verb {
    SET,
    GET,
    DELETE,
}

impl TryFrom<&str> for Verb {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "SET" => Ok(Verb::SET),
            "GET" => Ok(Verb::GET),
            "DELETE" => Ok(Verb::DELETE),
            _ => Err(()),
        }
    }
}

pub fn is_valid_verb(text: &str) -> bool {
    Verb::try_from(text.to_uppercase().as_str()).is_ok()
}

#[cfg(test)]
mod test {
    use crate::util::is_valid_verb;

    #[test]
    fn test_is_valid_verb() {
        // Invalid test case
        {
            let expected_outcome = false;
            let received_outcome = is_valid_verb("hello");

            assert_eq!(expected_outcome, received_outcome);
        }
        // Valid test case
        {
            let expected_outcome = true;
            let received_outcome = is_valid_verb("get");

            assert_eq!(expected_outcome, received_outcome);
        }
    }
}

pub fn parse_command(text: String) {
    let s: Vec<&str> = text.split(' ').collect();

    let v = s.get(0).expect("Command should be a space seperated text");

    if !is_valid_verb(&v.to_string()) {
        panic!("Unknown command");
    }

    let binding = v.to_uppercase();
    let command = binding.as_str();
    let verb = Verb::try_from(command).expect("Command is valid");

    match verb {
        Verb::DELETE => {
            let key = s.get(1).expect("Command should be a space seperated text");
            let success = Database::delete(key);

            if success {
                println!("Row 1\n");
            } else {
                println!("Row 0\n");
            }
        }
        Verb::GET => {
            let option = s.get(1).expect("Command should be a space seperated text");
            let row = Database::get(*option);
            println!("{:#?} \n", row);
        }
        Verb::SET => {
            let key = s.get(1).expect("Command should be a space seperated text");
            let value = s.get(2).expect("Command should be a space seperated text");

            let success = Database::set(key, value);

            if success {
                println!("Row 1\n");
            } else {
                println!("Row 0\n");
            }
        }
    }
}
