fn main() {
    // 정점 4개(0, 1, 2, 3)인 그래프
    // graph[i]에는 "i번 정점에서 갈 수 있는 이웃들"이 들어간다
    let mut graph: Vec<Vec<usize>> = vec![Vec::new(); 4];

    // 0번 정점과 1번 정점을 잇는다 (양방향이라 양쪽 모두 적는다)
    graph[0].push(1);
    graph[1].push(0);
    // 0번과 2번을 잇는다
    graph[0].push(2);
    graph[2].push(0);
    // 2번과 3번을 잇는다
    graph[2].push(3);
    graph[3].push(2);

    // 0번 정점의 이웃들 출력
    println!("0번 정점 이웃: {:?}", graph[0]);
    // 전체 그래프 출력
    println!("전체 그래프: {:?}", graph);

    // 정점 5개(0, 1, 2, 3, 4)인 그래프
    // graph[i]에는 "i번 정점에서 갈 수 있는 이웃들"이 들어간다
    let mut graph: Vec<Vec<usize>> = vec![Vec::new(); 5];
    graph[0].push(1); // 0 <-> 1
    graph[1].push(0);
    graph[1].push(2); // 1 <-> 2
    graph[2].push(1);
    graph[1].push(3); // 1 <-> 3
    graph[3].push(1);
    graph[3].push(4); // 3 <-> 4
    graph[4].push(3);

    println!("정점 1의 이웃들: {:?}", graph[1]);
    println!("전체 그래프: {:?}", graph);
}
