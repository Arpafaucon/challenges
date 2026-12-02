use num_enum::IntoPrimitive;
use clap::Parser;

#[derive(Debug, Parser)]
#[command()]
struct Args {
    #[arg(long)]
    path: String,
    #[arg(long, default_value_t = false)]
    pm: bool,
}

#[repr(u8)]
#[derive(Clone, PartialEq, Eq, IntoPrimitive, Hash, Copy)]
enum Waypoint {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

#[derive(Debug)]
enum WpError {
    // #[allow(unused)]
    UnsupportedChar(char),
}
impl Waypoint {
    const NUM_WAYPOINT_COLORS: u8 = 6;

    const REVERSE_CHAIN: [Waypoint;11] = [Waypoint::V, Waypoint::B, Waypoint::G, Waypoint::Y, Waypoint::O, Waypoint::R, Waypoint::V, Waypoint::B, Waypoint::G, Waypoint::Y, Waypoint::O];

    fn distance_to_next(&self, color: &Waypoint) -> u8 {
        if self == color {
            Self::NUM_WAYPOINT_COLORS
        } else {
            (*color as u8 + Self::NUM_WAYPOINT_COLORS - *self as u8)
                % Self::NUM_WAYPOINT_COLORS
        }
    }

    fn choices_by_decr_distance(&self) -> &[Waypoint; 6]
    {
        let self_int: u8 = (*self).into();
        let rev_chain_index: usize =( Self::NUM_WAYPOINT_COLORS - self_int - 1).into();
        let rev_chain_end: usize = rev_chain_index + Self::NUM_WAYPOINT_COLORS as usize;
        assert!(rev_chain_index < Self::NUM_WAYPOINT_COLORS.into());
        Self::REVERSE_CHAIN[rev_chain_index..rev_chain_end].try_into().expect("Slice failed")
    }
}

impl TryFrom<char> for Waypoint {
    type Error = WpError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::R),
            'o' => Ok(Self::O),
            'y' => Ok(Self::Y),
            'g' => Ok(Self::G),
            'b' => Ok(Self::B),
            'v' => Ok(Self::V),
            u => Err(WpError::UnsupportedChar(u)),
        }
    }
}

fn parse_token_seq(line: &str) -> Result<Vec<Waypoint>, WpError>
{
    line.chars()
    .map(Waypoint::try_from)
    .collect::<Result<Vec<_>, _>>()
}

fn compute_distance(waypoints: &[Waypoint]) -> usize {
    let mut current = &Waypoint::R;
    let mut distance: usize = 0;
    for waypoint in waypoints {
        let dist: u8 = current.distance_to_next(waypoint);
        distance = distance.saturating_add(dist.into());
        current = waypoint;
    }
    distance
}

fn best_next_move(current: Waypoint, available: &[usize; Waypoint::NUM_WAYPOINT_COLORS as usize]) -> Option<(Waypoint, usize)> {
    for (ix, choice) in current.choices_by_decr_distance().iter().enumerate() {
        let choice_available = available[*choice as usize] > 0;
        if choice_available {

            let distance: usize = usize::from(Waypoint::NUM_WAYPOINT_COLORS) - ix;
            return Some((*choice, distance))
        }
    }
    None
}

fn compute_distance_reordered(waypoints: &[Waypoint]) -> usize {
    let mut move_store = [0usize; 6];
    let num_tokens = waypoints.len();
    for &token in waypoints {
        let wp_int: u8 = token.into();
        move_store[wp_int as usize] += 1;
    }

    // deplete move store
    let mut current = Waypoint::R;
    let mut distance : usize = 0;
    for _ in 0..num_tokens {
        let (next_move, move_distance) = best_next_move(current, &move_store).expect("no moves available");
        move_store[next_move as usize] -= 1;
        distance += move_distance;
        current = next_move;
    }
    distance

}

fn main() {
    let args = Args::parse();

    let line = std::fs::read_to_string(args.path)
        .expect("Read to string failed");
    let token_seq = parse_token_seq(line.trim()).expect("Conversion to tokens");
    let distance = if !args.pm {
        compute_distance(&token_seq)
    } else {
        compute_distance_reordered(&token_seq)
    };
    println!("Distance: {distance}");
}


#[cfg(test)]
mod test {
    fn line_to_distance(input: &str) -> usize {
        let token_seq = super::parse_token_seq(input).unwrap();
        super::compute_distance(&token_seq)
    }

    #[test]
    fn test(){
        assert_eq!(line_to_distance("obbvb"), 16);
        assert_eq!(line_to_distance("roygbv"),11);
        assert_eq!(line_to_distance("vbgyor"), 30);
        assert_eq!(line_to_distance("vvvvvv"), 35);
    }
}
