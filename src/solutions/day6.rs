use std::collections::HashMap;

use itertools::Itertools;
use petgraph::graph::NodeIndex;
use petgraph::graph::UnGraph;
use rustworkx_core::centrality::closeness_centrality;
use winnow::combinator::separated;
use winnow::combinator::terminated;

use crate::SolutionError;

use crate::parsing::*;

pub(crate) fn part1(input: &str) -> Result<String, SolutionError> {
    let rules = parse_input(input)?;
    let graph = build_graph(rules);
    let center = find_middle(&graph).ok_or("No center found")?;
    Ok(format!("{}", center))
}

pub(crate) fn part2(_input: &str) -> Result<String, SolutionError> {
    Err("Not implemented yet".into())
}

fn parse_rule<'i>() -> impl Parser<'i, (usize, Vec<usize>)> {
    let source = decimal();
    let destinations = separated(1.., decimal(), ",");
    (terminated(source, "-"), destinations)
}

fn parse_input(input: &str) -> Result<Vec<(usize, Vec<usize>)>, SolutionError> {
    separated(1.., parse_rule(), "\n")
        .trailing_eol()
        .parse_res(input)
}

fn build_graph(rules: Vec<(usize, Vec<usize>)>) -> UnGraph<usize, ()> {
    let mut graph = UnGraph::<usize, ()>::new_undirected();
    let mut node_indices = HashMap::new();
    for (source, destinations) in rules {
        let source_index = *node_indices
            .entry(source)
            .or_insert_with(|| graph.add_node(source));
        for dest in destinations {
            let dest_index = *node_indices
                .entry(dest)
                .or_insert_with(|| graph.add_node(dest));
            graph.add_edge(source_index, dest_index, ());
        }
    }
    graph
}

fn find_middle(graph: &UnGraph<usize, ()>) -> Option<usize> {
    let closeness = closeness_centrality(graph, false, 50);
    let center_index = closeness.iter().position_max_by(|one, other| {
        one.partial_cmp(other).unwrap_or(std::cmp::Ordering::Equal)
    })?;
    let center_node = graph.node_weight(NodeIndex::new(center_index))?;
    Some(*center_node)
}
