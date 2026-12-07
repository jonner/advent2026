use std::{collections::HashMap, str::FromStr};

use anyhow::anyhow;
use petgraph::{algo::floyd_warshall, graphmap::UnGraphMap};

fn main() {
    tracing_subscriber::fmt::init();
    let infile = std::env::args()
        .nth(1)
        .expect("Please provide an input file as an argument");
    let contents = std::fs::read_to_string(infile).expect("Failed to read file");
    let nodespecs: Vec<NodeSpec> = contents
        .lines()
        .map(|line| line.parse())
        .collect::<Result<_, _>>()
        .expect("Failed to parse input");
    let graph = build_graph(&nodespecs);
    let center_node = calculate_center(graph).expect("Failed to calculate center node");
    println!("Part 1: {center_node}")
}

#[derive(Debug, Clone)]
struct NodeSpec {
    id: u32,
    connections: Vec<u32>,
}

impl FromStr for NodeSpec {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (id, connections_str) = s
            .split_once("-")
            .ok_or_else(|| anyhow!("Invalid input string for Node"))?;
        let connections = connections_str
            .split(',')
            .map(|e| e.parse())
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            id: id.parse()?,
            connections,
        })
    }
}

#[tracing::instrument(ret, level = "debug")]
fn build_graph(nodespecs: &[NodeSpec]) -> UnGraphMap<u32, ()> {
    let edges = nodespecs
        .iter()
        .flat_map(|spec| spec.connections.iter().map(|nc| (spec.id, *nc)))
        .collect::<Vec<_>>();
    UnGraphMap::<u32, ()>::from_edges(edges.as_slice())
}

#[tracing::instrument(ret, level = "debug")]
fn calculate_center(graph: UnGraphMap<u32, ()>) -> anyhow::Result<u32> {
    let distances =
        floyd_warshall(&graph, |_| 1).map_err(|_| anyhow!("Failed to calculate floyd warshall"))?;
    tracing::debug!("calculated distances");
    let mut eccentricity = HashMap::new();

    for ((u, v), dist) in distances {
        if u != v {
            let entry = eccentricity.entry(u).or_insert(0);
            *entry = (*entry).max(dist);
        }
    }

    eccentricity
        .into_iter()
        .min_by_key(|&(_, ecc)| ecc)
        .map(|(node, _)| node)
        .ok_or_else(|| anyhow!("Failed to find min eccentricity"))
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn test_parsing() {
        _ = tracing_subscriber::fmt::try_init();
        let nodes: Vec<NodeSpec> = INPUT
            .lines()
            .map(|line| line.parse())
            .collect::<Result<_, _>>()
            .expect("Failed to parse input");
        assert_eq!(nodes.len(), 7);
    }

    #[test]
    fn test_graph() {
        _ = tracing_subscriber::fmt::try_init();
        let nodes: Vec<NodeSpec> = INPUT
            .lines()
            .map(|line| line.parse())
            .collect::<Result<_, _>>()
            .expect("Failed to parse input");
        let graph = build_graph(&nodes);
        tracing::debug!(?graph);
        assert_eq!(graph.node_count(), 9);
        assert_eq!(graph.edge_count(), 12);
    }

    #[test]
    fn test_part_1() {
        _ = tracing_subscriber::fmt::try_init();
        let nodes: Vec<NodeSpec> = INPUT
            .lines()
            .map(|line| line.parse())
            .collect::<Result<_, _>>()
            .expect("Failed to parse input");
        let graph = build_graph(&nodes);
        let center = calculate_center(graph).expect("Failed to calculate center");
        assert_eq!(center, 6);
    }
}
