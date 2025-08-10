
use crate::{day12, tests::read_file};

#[test]
fn test_day12_01_01() {

    let input = read_file("data/12_01");

    let result = day12::day12_01(input);

    assert_eq!(31, result);

}

// #[test]
// fn test_day12_01() {

//     let input = read_file("data/12");

//     let result = day12::day12_01(input);

//     assert_eq!(0, result);

// }

// #[test]
// fn test_day12_02_01() {

//     let input = read_file("data/12_01");

//     let result = day12::day12_02(input);

//     assert_eq!(2713310158, result);

// }

// #[test]
// fn test_day12_02() {

//     let input = read_file("data/12");

//     let result = day12::day12_02(input);

//     assert_eq!(0, result);

// }
