use std::collections::HashMap;

/**
 * The hash map is the graph, key is the node and the vector is all its edges
 * 
 * Note. It's assumed that the target node also has its own edge spec for it to be bi-directional
 */
pub fn djikstra_traverse(hash_map: HashMap<u32, Vec<u32>>, origin: u32, target: u32) -> Option<u16> {
    /*
    Create a set of all unvisited nodes: the unvisited set.
    Assign to every node a distance from start value: for the starting node, it is zero, and for all other nodes, it is infinity,
    since initially no path is known to these nodes. During execution, the distance of a node N is the length of the shortest path
    discovered so far between the starting node and N.
    */
    /*
     * key is node id, entry is distance from origin found so far
     */
    let mut graph: HashMap<u32, Node> = HashMap::new();
    graph.insert(origin, Node { distance: 0, visited: false });
    for node in hash_map.clone() {
        graph.entry(node.0).or_insert(Node { distance: u16::MAX, visited: false});
    }
    
    loop {
        //println!("");
        //println!("loop");
        
        let smallest_distance_node_id = {
            let mut current_fewest_steps_node_id: Option<u32> = None;
            for (id, node) in graph.clone() {
                if node.distance == u16::MAX {
                    //println!("Bro, you cannot add this node as a smallest distance node its not connected my man korben {}", id);
                    continue;
                }
                if node.visited {
                    //println!("Bro, you cannot add this node its already visited {}", id);
                    continue;
                }
                match current_fewest_steps_node_id {
                    None => {
                        current_fewest_steps_node_id = Some(id)
                    },
                    Some(one_more_id) => {
                        if graph.get(&id).expect("Id should exist").distance < graph.get(&one_more_id).expect("Id should exist").distance {
                            current_fewest_steps_node_id = Some(id)
                        }
                    }
                }
            }
            current_fewest_steps_node_id
        };
        //println!("Im sorting to find smallest and found {:?}", smallest_distance_node_id);
        
        /*
        From the unvisited set, select the current node to be the one with the smallest (finite) distance; initially, this is the starting
        node (distance zero). If the unvisited set is empty, or contains only nodes with infinite distance (which are unreachable),
        then the algorithm terminates by skipping to step 6. If the only concern is the path to a target node, the algorithm terminates
        once the current node is the target node. Otherwise, the algorithm continues.
        
        For the current node, consider all of its unvisited neighbors and update their distances through the current node; compare the
        newly calculated distance to the one currently assigned to the neighbor and assign the smaller one to it. For example, if the
        current node A is marked with a distance of 6, and the edge connecting it with its neighbor B has length 2, then the distance
        to B through A is 6 + 2 = 8. If B was previously marked with a distance greater than 8, then update it to 8 (the path to B through
        A is shorter). Otherwise, keep its current distance (the path to B through A is not the shortest).

        After considering all of the current node's unvisited neighbors, the current node is removed from the unvisited set. Thus a visited
        node is never rechecked, which is correct because the distance recorded on the current node is minimal (as ensured in step 3), and
        thus final. Repeat from step 3.

        Once the loop exits (steps 3–5), every visited node contains its shortest distance from the starting node.
        */
        match smallest_distance_node_id {
            None => return None,
            Some(id) => {
                let distance = graph.get(&id).expect("This id should exist").distance;
                if id == target {
                    return Some(distance)
                }
                
                //println!("Marking id={} as visited", id);
                graph.insert(id, Node { distance, visited: true });
                for connected_node_id in hash_map.get(&id).expect("I should exist here") {
                    //println!("Im connected to {}", connected_node_id);
                    
                    if let Some(connected_node) = graph.get(&connected_node_id) {
                        if distance + 1 < connected_node.distance {
                            //println!("Replacing value of id={} with {}", connected_node_id, distance + 1);
                            if target == *connected_node_id {
                                //println!("dude im there!?");
                                return Some(distance + 1)
                            }
                            graph.insert(*connected_node_id, Node { distance: distance + 1, visited: false });
                        } else {
                            //println!("The distance {} in id={} is not better to what im comparing to->{}, so im ignoring", connected_node.distance, connected_node_id, distance + 1);
                        }
                    } else {
                        panic!("Arrived at a node that has no connection entries id={}", connected_node_id);
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Node {
    distance: u16,
    visited: bool
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unavailable_path() {
        let mut grid: HashMap<u32, Vec<u32>> = HashMap::new();
        grid.insert(1, vec![3]);
        grid.insert(3, vec![1]);
        grid.insert(2, vec![]);
        assert_eq!(djikstra_traverse(grid, 1, 2), None);
    }

    #[test]
    fn already_there() {
        let mut grid: HashMap<u32, Vec<u32>> = HashMap::new();
        grid.insert(1, vec![3]);
        assert_eq!(djikstra_traverse(grid, 1, 1), Some(0));
    }

    #[test]
    fn short_path() {
        let mut grid: HashMap<u32, Vec<u32>> = HashMap::new();
        grid.insert(1, vec![2]);
        grid.insert(2, vec![1]);
        assert_eq!(djikstra_traverse(grid, 1, 2), Some(1));
    }

    #[test]
    fn more_paths() {
        let mut grid: HashMap<u32, Vec<u32>> = HashMap::new();
        grid.insert(1, vec![2]);
        grid.insert(2, vec![1]);
        grid.insert(2, vec![3]);
        grid.insert(3, vec![2]);
        assert_eq!(djikstra_traverse(grid, 1, 3), Some(2));
    }

    #[test]
    fn even_more_paths() {
        let mut grid: HashMap<u32, Vec<u32>> = HashMap::new();
        grid.insert(1, vec![2]);
        grid.insert(2, vec![3,4]);
        grid.insert(4, vec![]);
        grid.insert(3, vec![5,6]);
        grid.insert(5, vec![]);
        grid.insert(6, vec![2,7]);
        grid.insert(7, vec![7]);
        assert_eq!(djikstra_traverse(grid, 1, 7), Some(4));
    }

    #[test]
    fn detour() {
        // one short and one long, needs to find the short version
        let mut grid: HashMap<u32, Vec<u32>> = HashMap::new();
        grid.insert(1, vec![2]);
        grid.insert(2, vec![3,7]);
        grid.insert(3, vec![4]);
        grid.insert(4, vec![5]);
        grid.insert(5, vec![6]);
        grid.insert(6, vec![7]);
        grid.insert(7, vec![8]);
        grid.insert(8, vec![]);
        assert_eq!(djikstra_traverse(grid, 1, 8), Some(3));
    }
}