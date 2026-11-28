fn partition(arr: &mut Vec<i32>, low: usize, high: usize) -> usize {
    let pivot: i32 = arr[high];
    let mut i: usize = low;
    for j in low..high {
        if arr[j] <= pivot {
            arr.swap(i, j);
            i += 1;
        }
    }
    arr.swap(i, high);
    i
}

fn quicksort(arr: &mut Vec<i32>, low: usize, high: usize) {
    if low < high {
        let p: usize = partition(arr, low, high);
        if p > 0 {
            quicksort(arr, low, p - 1);
        }
        quicksort(arr, p + 1, high);
    }
}

fn mat_mul(a: &Vec<Vec<i32>>, b: &Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let rows: usize = a.len();
    let cols: usize = b[0].len();
    let inner: usize = b.len();
    let mut res: Vec<Vec<i32>> = vec![vec![0; cols]; rows];
    for i in 0..rows {
        for j in 0..cols {
            let mut sum: i32 = 0;
            for k in 0..inner {
                sum += a[i][k] * b[k][j];
            }
            res[i][j] = sum;
        }
    }
    res
}

fn bfs_distances(adj: &Vec<Vec<usize>>, start: usize) -> Vec<i32> {
    let n: usize = adj.len();
    let mut dist: Vec<i32> = vec![-1; n];
    let mut queue: Vec<usize> = Vec::new();
    let mut head: usize = 0;

    dist[start] = 0;
    queue.push(start);

    while head < queue.len() {
        let u: usize = queue[head];
        head += 1;
        for &v in &adj[u] {
            if dist[v] == -1 {
                dist[v] = dist[u] + 1;
                queue.push(v);
            }
        }
    }
    dist
}

fn main() {
    let mut data: Vec<i32> = vec![34, 7, 23, 32, 5, 62, 12, 1, 90, 18];
    let last_idx: usize = data.len() - 1;
    quicksort(&mut data, 0, last_idx);
    println!("sorted: {:?}", data);

    let m1: Vec<Vec<i32>> = vec![vec![1, 2, 3], vec![4, 5, 6]];
    let m2: Vec<Vec<i32>> = vec![vec![7, 8], vec![9, 10], vec![11, 12]];
    let prod: Vec<Vec<i32>> = mat_mul(&m1, &m2);
    println!("mat_mul[0] = {:?}", prod[0]);
    println!("mat_mul[1] = {:?}", prod[1]);

    let adj: Vec<Vec<usize>> = vec![
        vec![1, 2],
        vec![0, 3, 4],
        vec![0, 4],
        vec![1, 5],
        vec![1, 2, 5],
        vec![3, 4],
    ];
    let dists: Vec<i32> = bfs_distances(&adj, 0);
    println!("bfs from 0: {:?}", dists);
}
