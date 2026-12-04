use std::array;
use std::error::Error;
use std::fmt::Display;
use std::io::{self, Read};

use nom::bytes::complete::take_until;
use nom::sequence::delimited;
use nom::{
    IResult, Parser,
    combinator::map_res,
};
use nom::bytes::complete::{tag, take_while_m_n};

fn main() -> Result<(), Box<dyn Error>> {
    let input: String = load_input().unwrap();
    let s: &str = input.as_str();
    let (remaining, output) = take_gifts(s).unwrap();
    println!("{}", output);
    println!("\n-----\n{}", remaining);
    Ok(())
}

fn load_input() -> io::Result<String> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    Ok(buffer)
}

pub struct Gift([bool; 9]);

impl Gift {}

impl Display for Gift {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = self.0.iter().enumerate().map(|(i, e)| {
            write!(
                f,
                "{}{}",
                if *e { "#" } else { "." },
                if (i+1) % 3 == 0 { "\n" } else { "" }
            )
        }).collect::<Vec<_>>();
        Ok(())
    }
}

pub fn to_array(input: &str) -> Result<Gift, nom::error::Error<&str>> {
    let mut it = input.chars().filter(|c| *c != '\n').map(|c| c == '#');

    Ok(Gift(array::from_fn(|_| it.next().unwrap())))
}

pub fn take_gifts(input: &str) -> IResult<&str, Gift> {
    map_res(
        delimited(take_until("\n"), take_until("\n\n"), take_until("\n")),
        to_array,
    )
    .parse(input)
}
