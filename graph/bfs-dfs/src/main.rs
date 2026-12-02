use std::collections::VecDeque;

fn dfs(graph: &Vec<Vec<usize>>, current: usize, visited: &mut Vec<bool>) {
    // 현재 정점에 방문 표시를 한다
    visited[current] = true;

    // 현재 정점을 방문(출력) 한다
    println!("방문: {}", current);

    // 현재 정점의 이웃들을 하나씩 살핀다
    for &next in &graph[current] {
        // 아직 안 가본 이웃이면
        if !visited[next] {
            // 그 이웃으로 깊이 들어간다 (재귀호출)
            dfs(graph, next, visited);
        }
    }
}

fn bfs(graph: &Vec<Vec<usize>>, visit: usize, visited: &mut Vec<bool>) {
    // 앞으로 방문할 정점들이 줄 서 있는 큐
    let mut queue = VecDeque::new();
    // 출발점은 0번: 방문 표시를 하고 줄에 세운다.
    visited[visit] = true;
    queue.push_back(visit);

    // 줄이 빌때까지 반복한다.
    while let Some(current) = queue.pop_front() {
        // 줄 맨 앞 정점을 꺼내서 방문 (출력) 한다.
        println!("방문: {}", current);

        // 꺼낸 정점의 이웃들을 하나씩 살핀다.
        for &next in &graph[current] {
            // 아직 안 가본 이웃이라면
            if !visited[next] {
                visited[next] = true; // 줄에 세우기 전에 방문 표시를 한다
                queue.push_back(next); // 줄 맨 뒤에 세운다
            }
        }
    }
}

fn main() {
    // graph: 0-1, 1-2, 1-3, 3-4
    let graph: Vec<Vec<usize>> = vec![
        vec![1],       // 0번의 이웃
        vec![0, 2, 3], // 1번의 이웃
        vec![1],       // 2번의 이웃
        vec![1, 4],    // 3번의 이웃
        vec![3],       // 4번의 이웃
    ];

    println!("============ bfs org ==============");
    // 방문 여부 기록: 처음엔 모두 fase (아직 안 가봄)
    let mut visited = vec![false; graph.len()];
    // 앞으로 방문할 정점들이 줄 서 있는 큐
    let mut queue = VecDeque::new();
    // 출발점은 0번: 방문 표시를 하고 줄에 세운다.
    visited[3] = true;
    queue.push_back(3);

    // 줄이 빌때까지 반복한다.
    while let Some(current) = queue.pop_front() {
        // 줄 맨 앞 정점을 꺼내서 방문 (출력) 한다.
        println!("방문: {}", current);

        // 꺼낸 정점의 이웃들을 하나씩 살핀다.
        for &next in &graph[current] {
            // 아직 안 가본 이웃이라면
            if !visited[next] {
                visited[next] = true; // 줄에 세우기 전에 방문 표시를 한다
                queue.push_back(next); // 줄 맨 뒤에 세운다
            }
        }
    }

    println!("============ bfs other ============");
    // 방문 여부 기록: 처음엔 모두 fase (아직 안 가봄)
    let mut visited = vec![false; graph.len()];
    bfs(&graph, 3, &mut visited);

    // 같은 그래프: 0-1, 1-2, 1-3, 3-4 (양방향)
    let graph: Vec<Vec<usize>> = vec![
        vec![1],       // 0번의 이웃
        vec![0, 2, 3], // 1번의 이웃
        vec![1],       // 2번의 이웃
        vec![1, 4],    // 3번의 이웃
        vec![3],       // 4번의 이웃
    ];

    println!("============ dfs1 ==============");
    // 방문기록: 처음엔 모두 false
    let mut visited: Vec<bool> = vec![false; graph.len()];

    // 0번에서 출발한다.
    dfs(&graph, 0, &mut visited);

    let graph: Vec<Vec<usize>> = vec![
        vec![1, 2], // 0번의 이웃
        vec![0, 3], // 1번의 이웃
        vec![0, 4], // 2번의 이웃
        vec![1],    // 3번의 이웃
        vec![2],    // 4번의 이웃
    ];

    println!("============ dfs ex ==============");
    // 방문기록: 처음엔 모두 false
    let mut visited: Vec<bool> = vec![false; graph.len()];

    // 0번에서 출발한다.
    dfs(&graph, 0, &mut visited);

    println!("============ bfs ex ============");
    // 방문 여부 기록: 처음엔 모두 fase (아직 안 가봄)
    let mut visited = vec![false; graph.len()];
    bfs(&graph, 0, &mut visited);
}
