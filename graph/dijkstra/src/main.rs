use std::cmp::Reverse;
use std::collections::BinaryHeap;

// start에서 모든 정점까지의 최단 거리를 구하는 함수
fn dijkstra(graph: &Vec<Vec<(usize, u32)>>, start: usize) -> Vec<u32> {
    // 거리 기록: 처음엔 "아직 모름"기 때문에 아주 큰 값을 넣음. visited로 사용
    let mut dist = vec![u32::MAX; graph.len()];
    // 거기가 가까운 곳을 먼저 방문하기 위해 최소 힙을 설정
    let mut heap = BinaryHeap::new();

    // 출발점 자신은 거리가 0이다.
    dist[start] = 0;
    // (거리, 정점)을 힙에 넣는다.
    heap.push(Reverse((0, start)));

    // 힙이 빌때까지 반복한다.
    while let Some(Reverse((d, current))) = heap.pop() {
        // 이미 더 짧은 기록이 있다면, 건너 뛴다.
        if dist[current] < d {
            continue;
        }

        // 현재 정점의 이웃들을 하나씩 살핀다.
        for &(next, weight) in &graph[current] {
            // current를 거처서 next로 가는 거리를 계산한다.
            let new_dist = d + weight;

            // 기존 기록보다 작으면 갱신 & 방문한다.
            if new_dist < dist[next] {
                dist[next] = new_dist;
                heap.push(Reverse((new_dist, next)));
            }
        }
    }
    dist
}

fn main() {
    // 간선: 0-1(4), 0-2(1), 2-1(2), 1-3(5), 2-3(8) (모두 양방향)
    let graph: Vec<Vec<(usize, u32)>> = vec![
        vec![(1, 4), (2, 1)],         // 0번 이웃
        vec![(0, 4), (2, 2), (3, 5)], // 1번 이웃
        vec![(0, 1), (1, 2), (3, 8)], // 2번 이웃
        vec![(1, 5), (2, 8)],         // 3번 이웃
    ];

    // 0번에서 출발한 최단 거리를 구한다
    let distance = dijkstra(&graph, 0);
    println!("first distance = {:?}", distance);

    // 간선: 0-1(4), 0-2(1), 2-1(2), 1-3(5), 2-3(8), 3-4(2) (모두 양방향)
    let graph: Vec<Vec<(usize, u32)>> = vec![
        vec![(1, 4), (2, 1)],         // 0번 이웃
        vec![(0, 4), (2, 2), (3, 5)], // 1번 이웃
        vec![(0, 1), (1, 2), (3, 8)], // 2번 이웃
        vec![(1, 5), (2, 8), (4, 2)], // 3번 이웃
        vec![(3, 2)],                 // 4번 이웃
    ];

    // 0번에서 출발한 최단 거리를 구한다
    let distance = dijkstra(&graph, 0);
    println!("second = {:?}", distance);
}
