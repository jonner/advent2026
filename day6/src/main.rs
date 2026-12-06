use std::str::FromStr;

use petgraph::graphmap::UnGraphMap;

fn main() {
    println!("Hello, world!");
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
            .ok_or_else(|| anyhow::anyhow!("Invalid input string for Node"))?;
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
        .into_iter()
        .flat_map(|spec| spec.connections.iter().map(|nc| (spec.id, *nc)))
        .collect::<Vec<_>>();
    UnGraphMap::<u32, ()>::from_edges(edges.as_slice())
}

#[cfg(test)]
mod test {
    use petgraph::visit::EdgeCount;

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
}
