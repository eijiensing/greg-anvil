use std::collections::{HashMap, VecDeque};
use std::fmt;

fn main() {
    let hits = calculate(vec![Hits::Punch, Hits::Bend, Hits::Draw], 77).unwrap();
    for (i, hit) in hits.into_iter().enumerate() {
        println!("{}.\t{hit}", i + 1)
    }
}

fn calculate(last_hits: Vec<Hits>, target_value: i32) -> Option<Vec<Hits>> {
    let start: i32 = last_hits.iter().map(|h| *h as i32).sum();

    if start == target_value {
        return Some(last_hits.to_vec());
    }

    let mut queue = VecDeque::new();
    let mut visited: HashMap<i32, (i32, Hits)> = HashMap::new();

    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        for hit in Hits::ALL {
            let next = current + hit as i32;

            if visited.contains_key(&next) {
                continue;
            }

            visited.insert(next, (current, hit));

            if next == target_value {
                // Reconstruct the additional hits
                let mut additional = Vec::new();
                let mut value = next;

                while value != start {
                    let (previous, hit) = visited[&value];

                    additional.push(hit);
                    value = previous;
                }

                additional.reverse();

                let mut last_three_hits = last_hits;
                last_three_hits.reverse();

                additional.extend(last_three_hits);

                return Some(additional);
            }

            queue.push_back(next);
        }
    }

    None
}

#[derive(Clone, Copy)]
#[repr(i32)]
enum Hits {
    LightHit = -3,
    MediumHit = -6,
    Punch = 2,
    Bend = 7,
    HardHit = -5,
    Draw = -15,
    Upset = 13,
    Shrink = 16,
}

impl Hits {
    const ALL: [Hits; 8] = [
        Hits::LightHit,
        Hits::MediumHit,
        Hits::Punch,
        Hits::Bend,
        Hits::HardHit,
        Hits::Draw,
        Hits::Upset,
        Hits::Shrink,
    ];
}

impl fmt::Display for Hits {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let text = match self {
            Hits::LightHit => "Light Hit",
            Hits::MediumHit => "Medium Hit",
            Hits::Punch => "Punch",
            Hits::Bend => "Bend",
            Hits::HardHit => "Hard Hit",
            Hits::Draw => "Draw",
            Hits::Upset => "Upset",
            Hits::Shrink => "Shrink",
        };

        write!(f, "{}", text)
    }
}
