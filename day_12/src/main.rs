use std::array;
use std::error::Error;
use std::fmt::Display;
use std::io::{self, Read};

use nom::bytes::complete::{is_a, tag, take_while_m_n};
use nom::bytes::complete::{take, take_until};
use nom::character::complete::{char, i32, usize};
use nom::multi::{many_till, many0, many1};
use nom::sequence::{delimited, preceded};
use nom::{IResult, Parser, combinator::map_res};

fn main() -> Result<(), Box<dyn Error>> {
    let input: String = load_input().unwrap();
    let s: &str = input.as_str();
    let (remaining, gifts) = take_gifts(s).unwrap();
    let (remaining, regions) = take_regions(remaining).unwrap();
    assert_eq!(remaining, "\n");
    solve(gifts.clone(), regions[1].clone());
    // println!("{}", gifts[2]);
    // println!("\n-----\n");
    // println!("{}", regions[2]);
    // println!("\n-----\n{}", remaining);
    Ok(())
}

fn load_input() -> io::Result<String> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    Ok(buffer)
}

#[derive(Clone)]
pub struct Gift([bool; 9]);


impl Gift {}

impl Display for Gift {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = self
            .0
            .iter()
            .enumerate()
            .map(|(i, e)| {
                write!(
                    f,
                    "{}{}",
                    if *e { "#" } else { "." },
                    if (i + 1) % 3 == 0 { "\n" } else { "" }
                )
            })
            .collect::<Vec<_>>();
        Ok(())
    }
}

pub fn to_gift(input: &str) -> Result<Gift, nom::error::Error<&str>> {
    let mut it = input.chars().filter(|c| *c != '\n').map(|c| c == '#');

    Ok(Gift(array::from_fn(|_| it.next().unwrap())))
}

pub fn take_gift(input: &str) -> IResult<&str, Gift> {
    let (input, _) = many0(tag("\n")).parse(input)?;
    let (input, _) = i32(input)?;
    let (input, _) = tag(":\n")(input)?;
    map_res(take(12usize), to_gift).parse(input)
}

pub fn take_gifts(input: &str) -> IResult<&str, Vec<Gift>> {
    many1(take_gift).parse(input)
}

#[derive(Clone)]
pub struct Region {
    length: usize,
    height: usize,
    gifts_needed: Vec<usize>,
}

impl Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}x{}: {:?}",
            self.length, self.height, self.gifts_needed
        )
    }
}

pub fn take_region(input: &str) -> IResult<&str, Region> {
    let (input, _) = many0(tag("\n")).parse(input)?;
    let (input, length) = usize(input)?;
    let (input, _) = char('x')(input)?;
    let (input, height) = usize(input)?;
    let (input, _) = char(':')(input)?;

    let (input, gifts_needed) = many1(preceded(char(' '), usize)).parse(input)?;
    Ok((
        input,
        Region {
            length,
            height,
            gifts_needed,
        },
    ))
}

pub fn take_regions(input: &str) -> IResult<&str, Vec<Region>> {
    many1(take_region).parse(input)
}

// pub struct AvailableFlatGifts {
//
// }
//
// impl AvailableFlatGifts {
//     pub fn pop(&mut self) -> FlatGift {
//
//     }
// }

pub fn solve(gifts: Vec<Gift>, region: Region) -> bool{
    let mut flat =  vec![false; region.length * region.height];

    true
}
