use std::collections::{HashMap, HashSet, VecDeque};

// only internal nodes have connectivity to 4 other nodes
// corners nodes only connect to 2, edge nodes to 3
// 
// if we recursively remove the perimeter until only one
// internal node remains, that must be the centre
//
pub fn solve1(mut grid: HashMap<usize, HashSet<usize>>) -> usize {
    
    while grid.len() > 1 {
        //println!("grid length: {}", grid.len());
        //grid.retain(|_, v| v.len() > 3)

        let removed = grid.extract_if(|_, v| v.len() < 4)
            .collect::<HashMap<usize, HashSet<usize>>>()
            .into_keys()
            .collect::<Vec<usize>>();

        for set in grid.values_mut() {
            for node in &removed {
                set.remove(&node);
            }
        }

    }

    grid.into_keys().collect::<Vec<usize>>()[0]
}

pub fn solve2(grid: HashMap<usize, HashSet<usize>>) -> (usize, usize) {

    if let Some(mut axes) = orient_grid(&grid) {
        let (x, y) = axes.locate(&grid, 2026);

        print!("Located node 2026 at ({x}, {y})");

        return (x, y);
    } else {
        println!("Failed miserably")
    }

    (0, 0)
}

pub struct Axes {
    origin: usize,
    end_x:  usize,
    end_y:  usize,
    edge_l: usize,
    o_dists: HashMap<usize, usize>,
    x_dists: HashMap<usize, usize>
}

impl Axes {

    pub fn new(origin: usize, corners: &Vec<usize>, grid: &HashMap<usize, HashSet<usize>>) -> Self {
        let edge_l = grid.len().isqrt() - 1;
 
        let o_dists = get_distances(grid, origin);

        println!("Looking for edges from origin {origin}, length {edge_l}");
        for c in corners {
            println!("Corner {c} is at distance {}", o_dists.get(&c).unwrap());
        }

        // get edges connected to origin
        let edges = o_dists.iter()
            .filter(|(k, d)| corners.contains(k) && **d == edge_l)
            .map(|(k, _)| *k)
            .collect::<Vec<usize>>();

        println!("Got edges for corner {origin}: {:?}", edges);

        Axes {
            origin,
            end_x: edges[0],
            end_y: edges[1],
            edge_l,
            o_dists,
            x_dists: HashMap::new(),
        }
    }

    pub fn locate(&mut self, grid: &HashMap<usize, HashSet<usize>>, node: usize) -> (usize, usize) {

        let o_dist = *self.o_dists.get(&node).unwrap();

        if self.x_dists.is_empty() {
            self.x_dists = get_distances(grid, self.end_x);
        }

        let x_dist = *self.x_dists.get(&node).unwrap();

        let y = (o_dist + x_dist - self.edge_l)/2;
        let x = o_dist - y;

        (x, y)
    }

    pub fn swap_xy(mut self) -> Self {
        self.x_dists.clear();

        Axes {
            origin: self.origin,
            end_x: self.end_y,
            end_y: self.end_x,
            edge_l: self.edge_l,
            o_dists: self.o_dists,
            x_dists: self.x_dists,
        }
    }

}

pub fn orient_grid(grid: &HashMap<usize, HashSet<usize>>) -> Option<Axes> {
    const ABC: [(usize, usize); 3] = [(47, 30), (29, 59), (56, 35)];
    const A: usize = 1;
    const B: usize = 2;
    const C: usize = 3;

    let corners = grid.iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect::<Vec<usize>>();

    println!("Found corners: {:?}", corners);

    for c in &corners {
        println!("Trying node {c} as corner");

        let mut axes = Axes::new(*c, &corners, grid);

        let mut a = axes.locate(grid, A);
        let mut b = axes.locate(grid, B);
        let mut c = axes.locate(grid, C);

        let mut a_offset = xy_offset(ABC[A-1], a);
        let mut b_offset = xy_offset(ABC[B-1], b);
        let mut c_offset = xy_offset(ABC[C-1], c);

        if a_offset == b_offset
            && b_offset == c_offset {
            println!("Matched ABC with offset {:?}", a_offset);

            println!("A at {:?}", &a);
            println!("B at {:?}", &b);
            println!("C at {:?}", &c);

            return Some(axes);
        } else {
            axes = axes.swap_xy();

            a = axes.locate(grid, A);
            b = axes.locate(grid, B);
            c = axes.locate(grid, C);

            a_offset = xy_offset(ABC[A-1], a);
            b_offset = xy_offset(ABC[B-1], b);
            c_offset = xy_offset(ABC[C-1], c);

            if a_offset == b_offset
                && b_offset == c_offset {
                println!("Matched ABC with offset {:?}", a_offset);

                return Some(axes);
            }
        }

    }

    None

}

pub fn xy_offset(a: (usize, usize), b: (usize, usize)) -> (isize, isize) {
    ((a.0 as isize - b.0 as isize), (a.1 as isize - b.1 as isize))
}

pub fn get_distances(grid: &HashMap<usize, HashSet<usize>>, node: usize) -> HashMap<usize, usize> {

    let mut visited: HashMap<usize, usize> = HashMap::new();
    let mut work_q: VecDeque<(usize, usize)> = VecDeque::new();

    work_q.push_back((node, 0));

    while let Some((n, d)) = work_q.pop_front() {
        if let Some(_) = visited.get(&n) {
            //println!("Skipping {v} - already visited.");
            continue
        } else {
            visited.insert(n, d);
            // println!("Got {n} at distance {d}");

            for neighbour in grid.get(&n).unwrap() {
                if let Some(_) = visited.get(neighbour) {
                    //println!("Skipping {v} - already visited.");
                    continue
                } else {
                    //println!("Found {neighbour} at distance {}", d+1);
                    work_q.push_back((*neighbour, d + 1));
                }
            }
        }
    }

    visited
}

pub fn manhattan(x_one: usize, y_one: usize, x_two: usize, y_two: usize) -> usize {
    let delta_x = if x_one >= x_two { x_one - x_two} else {x_two - x_one};
    let delta_y = if y_one >= y_two { y_one - y_two} else {y_two - y_one};

    delta_x + delta_y
}

pub fn parse(lines: Vec<&str>) -> HashMap<usize, HashSet<usize>> {

    let mut grid: HashMap<usize, HashSet<usize>> = HashMap::new();

    for l in lines {
        let parts: Vec<&str> = l.split('-').collect();
        let src: usize = parts[0].parse().unwrap();

        let mut dests: Vec<usize> = Vec::new();

        for d in parts[1].split(',') {
            dests.push(d.parse().unwrap());
        }

        for d in &dests {
            // insert links from each dest to src
            if let Some(set) = grid.get_mut(&d) {
                set.insert(src);
            } else {
                let mut set = HashSet::new();
                set.insert(src);
                grid.insert(*d, set);
            }
        }

        // insert links from src to each dest
        if let Some(set) = grid.get_mut(&src) {
            set.extend(dests);
        } else {
            grid.insert(src, HashSet::from_iter(dests));
        }
    }

    grid
}