use crate::_02::Color::{Blue, Green, Red};
use std::cmp;
use std::error::Error;
use std::str::FromStr;

#[derive(Copy, Clone)]
pub struct Set {
    blue: i32,
    green: i32,
    red: i32,
}

impl FromStr for Set {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(s.split(',')
            .filter_map(|cube| {
                let cube = cube.trim();
                let (count, color) = cube.split_once(' ')?;
                let count = count.parse::<i32>().ok()?;
                match color {
                    "blue" => Some(Blue(count)),
                    "green" => Some(Green(count)),
                    "red" => Some(Red(count)),
                    _ => None,
                }
            })
            .fold(
                Set {
                    blue: 0,
                    green: 0,
                    red: 0,
                },
                |mut set, color| {
                    match color {
                        Blue(count) => set.blue += count,
                        Green(count) => set.green += count,
                        Red(count) => set.red += count,
                    }
                    set
                },
            ))
    }
}

pub struct Game {
    id: i32,
    sets: Vec<Set>,
}

impl FromStr for Game {
    type Err = Box<dyn Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (id, sets) = s.split_once(':').ok_or("")?;
        let id = id.split_whitespace().last().ok_or("")?.parse::<i32>()?;

        let sets = sets
            .split(';')
            .filter_map(|set| set.parse::<Set>().ok())
            .collect();

        Ok(Game { id, sets })
    }
}

pub enum Color {
    Blue(i32),
    Green(i32),
    Red(i32),
}

pub fn parse_batch_games(input: impl Iterator<Item = String>) -> Option<Vec<Game>> {
    input.map(|s| s.parse::<Game>().ok()).collect()
}

pub fn is_impossible(game: &Game, max: &Set) -> bool {
    game.sets
        .iter()
        .all(|s| s.blue <= max.blue && s.green <= max.green && s.red <= max.red)
}

pub fn sum_impossible_game_ids(games: &[Game], max: Set) -> i32 {
    games
        .iter()
        .filter(|g| is_impossible(g, &max))
        .map(|g| g.id)
        .sum()
}

pub fn calculate_power(game: &Game) -> i32 {
    let min = Set {
        blue: i32::MIN,
        green: i32::MIN,
        red: i32::MIN,
    };

    let min = game.sets.iter().fold(min, |mut min, set| {
        min.blue = cmp::max(min.blue, set.blue);
        min.green = cmp::max(min.green, set.green);
        min.red = cmp::max(min.red, set.red);
        min
    });

    min.blue * min.green * min.red
}

pub fn sum_of_powers(games: &[Game]) -> i32 {
    games.iter().map(calculate_power).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc_common::input_parsing::Input::{Path, Raw};
    use aoc_common::input_parsing::to_lines;

    #[test]
    fn test_calculate_power() {
        assert_eq!(
            48,
            calculate_power(
                &"Game 1: 3 blue, 4 red; 1 red, 2 green, 6 blue; 2 green"
                    .parse::<Game>()
                    .unwrap()
            )
        );
        assert_eq!(
            12,
            calculate_power(
                &"Game 2: 1 blue, 2 green; 3 green, 4 blue, 1 red; 1 green, 1 blue"
                    .parse::<Game>()
                    .unwrap()
            )
        );
        assert_eq!(
            1560,
            calculate_power(
                &"Game 3: 8 green, 6 blue, 20 red; 5 blue, 4 red, 13 green; 5 green, 1 red"
                    .parse::<Game>()
                    .unwrap()
            )
        );
        assert_eq!(
            630,
            calculate_power(
                &"Game 4: 1 green, 3 red, 6 blue; 3 green, 6 red; 3 green, 15 blue, 14 red"
                    .parse::<Game>()
                    .unwrap()
            )
        );
        assert_eq!(
            36,
            calculate_power(
                &"Game 5: 6 red, 1 blue, 3 green; 2 blue, 1 red, 2 green"
                    .parse::<Game>()
                    .unwrap()
            )
        );
    }

    #[test]
    fn test_1_sample() {
        let input = to_lines(Raw("\
Game 1: 3 blue, 4 red; 1 red, 2 green, 6 blue; 2 green
Game 2: 1 blue, 2 green; 3 green, 4 blue, 1 red; 1 green, 1 blue
Game 3: 8 green, 6 blue, 20 red; 5 blue, 4 red, 13 green; 5 green, 1 red
Game 4: 1 green, 3 red, 6 blue; 3 green, 6 red; 3 green, 15 blue, 14 red
Game 5: 6 red, 1 blue, 3 green; 2 blue, 1 red, 2 green\
"));
        let max = Set {
            blue: 14,
            green: 13,
            red: 12,
        };

        let games = parse_batch_games(input).unwrap();

        assert_eq!(sum_impossible_game_ids(&games, max), 8);
    }

    #[test]
    fn test_1() {
        let input = to_lines(Path("../../input/2023/02.txt"));
        let max = Set {
            blue: 14,
            green: 13,
            red: 12,
        };

        let games = parse_batch_games(input).unwrap();

        assert_eq!(sum_impossible_game_ids(&games, max), 2_239);
    }

    #[test]
    fn test_2_sample() {
        let input = to_lines(Raw("\
Game 1: 3 blue, 4 red; 1 red, 2 green, 6 blue; 2 green
Game 2: 1 blue, 2 green; 3 green, 4 blue, 1 red; 1 green, 1 blue
Game 3: 8 green, 6 blue, 20 red; 5 blue, 4 red, 13 green; 5 green, 1 red
Game 4: 1 green, 3 red, 6 blue; 3 green, 6 red; 3 green, 15 blue, 14 red
Game 5: 6 red, 1 blue, 3 green; 2 blue, 1 red, 2 green\
"));

        let games = parse_batch_games(input).unwrap();
        let power_sum = sum_of_powers(&games);

        assert_eq!(power_sum, 2_286);
    }

    #[test]
    fn test_2() {
        let input = to_lines(Path("../../input/2023/02.txt"));

        let games = parse_batch_games(input).unwrap();
        let power_sum = sum_of_powers(&games);

        assert_eq!(power_sum, 83_435);
    }
}
