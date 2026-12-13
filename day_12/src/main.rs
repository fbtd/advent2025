use std::array;
use std::error::Error;
use std::fmt::Display;
use std::io::{self, Read};

use nom::bytes::complete::tag;
use nom::bytes::complete::take;
use nom::character::complete::{char, i32, usize};
use nom::multi::{many0, many1};
use nom::sequence::preceded;
use nom::{IResult, Parser, combinator::map_res};

fn main() -> Result<(), Box<dyn Error>> {
    let input: String = load_input().unwrap();
    let s: &str = input.as_str();
    let (remaining, gifts) = take_gifts(s).unwrap();
    let (remaining, mut regions) = take_regions(remaining).unwrap();
    assert_eq!(remaining, "\n");

    let solved = regions
        .iter_mut()
        .map(|r| solve(gifts.clone(), r))
        .filter(|x| *x)
        .count();
    println!("solved: {}", solved);

    // solve(gifts.clone(), &mut regions[2].clone());
    // println!("{}", gifts[4]);
    // println!("\n-----\n");
    // println!("\n-----\n{}", remaining);
    Ok(())
}

fn load_input() -> io::Result<String> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    Ok(buffer)
}

#[derive(Clone)]
pub struct GiftShape([bool; 9]);

impl GiftShape {}

impl Display for GiftShape {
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

pub fn to_gift_shape(input: &str) -> Result<GiftShape, nom::error::Error<&str>> {
    let mut it = input.chars().filter(|c| *c != '\n').map(|c| c == '#');

    Ok(GiftShape(array::from_fn(|_| it.next().unwrap())))
}

pub fn take_gift(input: &str) -> IResult<&str, GiftShape> {
    let (input, _) = many0(tag("\n")).parse(input)?;
    let (input, _) = i32(input)?;
    let (input, _) = tag(":\n")(input)?;
    map_res(take(12usize), to_gift_shape).parse(input)
}

pub fn take_gifts(input: &str) -> IResult<&str, Vec<GiftShape>> {
    many1(take_gift).parse(input)
}

// #[derive(Clone)]
// pub struct FlatGift(Vec<bool>);
//
// impl FlatGift {}

#[derive(Clone)]
pub struct Region {
    width: usize,
    height: usize,
    len: usize,
    pub gifts_needed: Vec<usize>,
    pub buffer: Vec<bool>,
}

impl Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}x{}: {:?}\n",
            self.width, self.height, self.gifts_needed
        )?;

        let _ = self
            .buffer
            .iter()
            .enumerate()
            .map(|(i, e)| {
                write!(
                    f,
                    "{}{}",
                    if *e { "#" } else { "." },
                    if (i + 1) % self.width == 0 { "\n" } else { "" }
                )
            })
            .collect::<Vec<_>>();
        Ok(())
    }
}

impl Region {
    pub fn perimeter(&self) -> usize {
        self.buffer.iter().enumerate().fold(0, |acc, (i, v)| {
            if *v {
                return acc;
            };
            let mut sum: usize = 0;

            if i < self.width
                || i >= self.len - self.width
                || i % self.width == 0
                || i % self.width == self.width - 1
            {
                sum += 1;
            }

            // LEFT
            if (i + 1) % self.width != 0 && self.buffer[i + 1] {
                sum += 1;
            }

            // RIGHT
            if i > 0 && (i - 1) % self.width != self.width && self.buffer[i - 1] {
                sum += 1;
            }

            // BELOW
            if i < self.len - self.width
                && (i + self.width) % self.height != 0
                && self.buffer[i + self.width]
            {
                sum += 1;
            }

            // ABOVE
            if i > self.width - 1
                && (i - self.width) % self.height != self.height
                && self.buffer[i - self.width]
            {
                sum += 1;
            }
            acc + sum
        })
    }

    fn is_the_middle_of_nowhere(&self, i: usize) -> bool {
        i > self.width
            && i < self.len - 4 * self.width - 3
            && i % self.width > 0
            && (i + 3) % self.width > 0
            && self.buffer[i - self.width..i - self.width + 3] == [false, false, false]
            && self.buffer[i + self.width * 4..i + self.width * 4 + 3] == [false, false, false]
            && !self.buffer[i - 1]
            && !self.buffer[i + self.width - 1]
            && !self.buffer[i + self.width * 2 - 1]
            && !self.buffer[i + 3]
            && !self.buffer[i + self.width + 3]
            && !self.buffer[i + self.width * 2 + 3]
    }

    fn try_place_gift_at(&mut self, gift: &Vec<bool>, i: usize) -> bool {
        if gift
            .iter()
            .enumerate()
            .any(|(gift_i, v)| *v && (gift_i + i >= self.len || self.buffer[gift_i + i]))
        {
            // println!("skip");
            return false;
        };

        gift.iter().enumerate().for_each(|(gift_i, v)| {
            if *v {
                self.buffer[gift_i + i] = true;
                // println!("x");
            }
        });

        // println!("place");
        true
    }

    fn remove_gift_at(&mut self, gift: &Vec<bool>, i: usize) {
        gift.iter().enumerate().for_each(|(gift_i, v)| {
            if *v {
                self.buffer[gift_i + i] = false;
            }
        });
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
            width: length,
            height,
            len: height * length,
            gifts_needed,
            buffer: vec![false; length * height],
        },
    ))
}

pub fn take_regions(input: &str) -> IResult<&str, Vec<Region>> {
    many1(take_region).parse(input)
}

#[derive(Debug)]
pub struct GiftPool {
    available: usize,
    flat_gifts: Vec<Vec<bool>>,
}

impl GiftPool {
    fn new(gift_shape: &GiftShape, region: &Region, gift_i: usize) -> GiftPool {
        let mut flat_gifts: Vec<Vec<bool>> = vec![Vec::new(); 8];
        let gap = vec![false; region.width - 3];

        // original
        flat_gifts[0].extend_from_slice(&gift_shape.0[0..3]);
        flat_gifts[0].extend(&gap);
        flat_gifts[0].extend_from_slice(&gift_shape.0[3..6]);
        flat_gifts[0].extend(&gap);
        flat_gifts[0].extend_from_slice(&gift_shape.0[6..9]);

        // V mirror
        [2, 1, 0]
            .iter()
            .for_each(|i| flat_gifts[1].push(gift_shape.0[*i as usize]));
        flat_gifts[1].extend(&gap);
        [5, 4, 3]
            .iter()
            .for_each(|i| flat_gifts[1].push(gift_shape.0[*i as usize]));
        flat_gifts[1].extend(&gap);
        [8, 7, 6]
            .iter()
            .for_each(|i| flat_gifts[1].push(gift_shape.0[*i as usize]));

        // H mirror
        [6, 7, 8]
            .iter()
            .for_each(|i| flat_gifts[2].push(gift_shape.0[*i as usize]));
        flat_gifts[2].extend(&gap);
        [3, 4, 5]
            .iter()
            .for_each(|i| flat_gifts[2].push(gift_shape.0[*i as usize]));
        flat_gifts[2].extend(&gap);
        [0, 1, 2]
            .iter()
            .for_each(|i| flat_gifts[2].push(gift_shape.0[*i as usize]));

        // turn right 1x
        [6, 3, 0]
            .iter()
            .for_each(|i| flat_gifts[3].push(gift_shape.0[*i as usize]));
        flat_gifts[3].extend(&gap);
        [7, 4, 1]
            .iter()
            .for_each(|i| flat_gifts[3].push(gift_shape.0[*i as usize]));
        flat_gifts[3].extend(&gap);
        [8, 5, 2]
            .iter()
            .for_each(|i| flat_gifts[3].push(gift_shape.0[*i as usize]));

        // turn right 1x, V mirror
        [0, 3, 6]
            .iter()
            .for_each(|i| flat_gifts[4].push(gift_shape.0[*i as usize]));
        flat_gifts[4].extend(&gap);
        [1, 4, 7]
            .iter()
            .for_each(|i| flat_gifts[4].push(gift_shape.0[*i as usize]));
        flat_gifts[4].extend(&gap);
        [2, 5, 8]
            .iter()
            .for_each(|i| flat_gifts[4].push(gift_shape.0[*i as usize]));

        // turn right 1x, H mirror
        [8, 5, 2]
            .iter()
            .for_each(|i| flat_gifts[5].push(gift_shape.0[*i as usize]));
        flat_gifts[5].extend(&gap);
        [3, 4, 5]
            .iter()
            .for_each(|i| flat_gifts[5].push(gift_shape.0[*i as usize]));
        flat_gifts[5].extend(&gap);
        [6, 3, 0]
            .iter()
            .for_each(|i| flat_gifts[5].push(gift_shape.0[*i as usize]));

        // turn right 2x
        [8, 7, 6]
            .iter()
            .for_each(|i| flat_gifts[6].push(gift_shape.0[*i as usize]));
        flat_gifts[6].extend(&gap);
        [5, 4, 3]
            .iter()
            .for_each(|i| flat_gifts[6].push(gift_shape.0[*i as usize]));
        flat_gifts[6].extend(&gap);
        [2, 1, 0]
            .iter()
            .for_each(|i| flat_gifts[6].push(gift_shape.0[*i as usize]));

        // turn right 3x
        [2, 5, 8]
            .iter()
            .for_each(|i| flat_gifts[7].push(gift_shape.0[*i as usize]));
        flat_gifts[7].extend(&gap);
        [1, 4, 7]
            .iter()
            .for_each(|i| flat_gifts[7].push(gift_shape.0[*i as usize]));
        flat_gifts[7].extend(&gap);
        [0, 3, 6]
            .iter()
            .for_each(|i| flat_gifts[7].push(gift_shape.0[*i as usize]));

        // println!("{}",flat_gifts.len());
        flat_gifts.sort();
        flat_gifts.dedup();
        // println!("{}\n",flat_gifts.len());
        GiftPool {
            available: region.gifts_needed[gift_i],
            flat_gifts,
        }
    }
}

pub struct Fit {
    i_pool: usize,
    i_flat_gift: usize,
    i_region: usize,
    perimeter: usize,
}

pub fn solve(gifts: Vec<GiftShape>, region: &mut Region) -> bool {
    let mut gift_pools: Vec<GiftPool> = gifts
        .iter()
        .enumerate()
        .map(|(i, gift_shape)| GiftPool::new(&gift_shape, &region, i))
        .collect();

    let dots_to_place = gifts
        .iter()
        .enumerate()
        .map(|(i, g)| g.0.iter().filter(|e| **e).count() * region.gifts_needed[i])
        .sum();

    if region.len < dots_to_place {
        println!("impossible to place here");
        return false;
    }

    loop {
        let to_place = gift_pools
            .iter_mut()
            .max_by(|x, y| x.available.cmp(&y.available))
            .unwrap()
            .available;
        if to_place == 0 {
            println!("FOUND!");
            // println!("FOUND!\n{}\n", region);
            return true;
        }

        //                    i_gift, i_region, perimeter
        // let mut best_fit: (usize, usize, usize) = (0, 0, usize::MAX);
        let mut best_fit = Fit {
            i_pool: 0,
            i_flat_gift: 0,
            i_region: 0,
            perimeter: usize::MAX,
        };

        for i_pool in 0..gift_pools.len() {
            if gift_pools[i_pool].available == 0 {
                continue;
            }
            for i_flat_gift in 0..gift_pools[i_pool].flat_gifts.len() {
                for i_region in 0..region.len {
                    if region.is_the_middle_of_nowhere(i_region) {
                        continue;
                    }
                    if (i_region + 2) % region.width < 2 {
                        continue;
                    }
                    if region
                        .try_place_gift_at(&gift_pools[i_pool].flat_gifts[i_flat_gift], i_region)
                    {
                        let perimeter = region.perimeter();
                        if perimeter < best_fit.perimeter {
                            best_fit = Fit {
                                i_pool,
                                i_flat_gift,
                                i_region,
                                perimeter,
                            };
                        }
                        region
                            .remove_gift_at(&gift_pools[i_pool].flat_gifts[i_flat_gift], i_region);
                    }
                }
            }
        }

        // no fit found :(
        if best_fit.perimeter == usize::MAX {
            println!("not foud :(\n{} still to place\n{}\n", to_place, region);
            return false;
        }

        assert!(region.try_place_gift_at(
            &gift_pools[best_fit.i_pool].flat_gifts[best_fit.i_flat_gift],
            best_fit.i_region
        ));

        gift_pools[best_fit.i_pool].available -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_perimeter() {
        let mut r = Region {
            width: 5,
            height: 5,
            len: 25,
            gifts_needed: vec![],
            buffer: vec![false; 25],
        };
        assert_eq!(r.perimeter(), 0);

        r.buffer[7] = true;
        assert_eq!(r.perimeter(), 4);

        r.buffer[0] = true;
        assert_eq!(r.perimeter(), 6);

        r.buffer[24] = true;
        assert_eq!(r.perimeter(), 8);
    }
}
