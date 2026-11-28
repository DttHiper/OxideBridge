use std::collections::{BTreeSet, BinaryHeap, VecDeque};

fn dijkstra(n: usize, adj: &Vec<Vec<(usize, i64)>>, src: usize) -> Vec<i64> {
    let inf: i64 = 1000000000;
    let mut dist: Vec<i64> = vec![inf; n];
    let mut pq: BinaryHeap<(i64, usize)> = BinaryHeap::new();

    dist[src] = 0;
    pq.push((0, src));

    while let Some(top) = pq.pop() {
        let d: i64 = -top.0;
        let u: usize = top.1;
        if d > dist[u] {
            continue;
        }
        for edge in &adj[u] {
            let v: usize = edge.0;
            let w: i64 = edge.1;
            if dist[u] + w < dist[v] {
                dist[v] = dist[u] + w;
                pq.push((-dist[v], v));
            }
        }
    }
    dist
}

fn kahn_topo_sort(n: usize, edges: &Vec<(usize, usize)>) -> Vec<usize> {
    let mut adj: Vec<Vec<usize>> = vec![vec![]; n];
    let mut indeg: Vec<usize> = vec![0; n];
    for e in edges {
        adj[e.0].push(e.1);
        indeg[e.1] += 1;
    }

    let mut q: VecDeque<usize> = VecDeque::new();
    for i in 0..n {
        if indeg[i] == 0 {
            q.push_back(i);
        }
    }

    let mut order: Vec<usize> = Vec::new();
    while let Some(u) = q.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                q.push_back(v);
            }
        }
    }
    order
}

fn main() {
    let mut adj: Vec<Vec<(usize, i64)>> = vec![vec![]; 6];
    adj[0].push((1, 4));
    adj[0].push((2, 2));
    adj[1].push((2, 5));
    adj[1].push((3, 10));
    adj[2].push((4, 3));
    adj[4].push((3, 4));
    adj[3].push((5, 11));
    adj[4].push((5, 2));

    let dists: Vec<i64> = dijkstra(6, &adj, 0);
    println!("dijkstra={:?}", dists);

    let edges: Vec<(usize, usize)> = vec![(0, 1), (0, 2), (1, 3), (2, 3), (3, 4), (2, 5), (5, 4)];
    let topo: Vec<usize> = kahn_topo_sort(6, &edges);
    let mut visited: BTreeSet<usize> = BTreeSet::new();
    for &u in &topo {
        visited.insert(u);
    }
    println!("topo={:?} complete={}", topo, visited.len() == 6);
}
