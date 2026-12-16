fn main() {
    let points=[[0,0],[6,0],[6,5],[3,2],[0,5]];
    let queries=[[2,1],[3,4],[4,3],[7,2],[0,0]];
    let n=points.len();
    let mut answer=vec![];
    for q in 0..queries.len() {
        let x=queries[q][0];
        let y=queries[q][1];
        let mut state=0;
        for i in 0..n {
            let j=(i+1)%n;
            let ax=points[i][0]-x;
            let ay=points[i][1]-y;
            let bx=points[j][0]-x;
            let by=points[j][1]-y;
            let cross=ax*by-ay*bx;
            if cross==0 && ax*bx+ay*by<=0 { state=2; break; }
            if (ay>0)!=(by>0) && (cross>0)==(by>ay) { state=1-state; }
        }
        answer.push(state);
    }
    println!("外0 内1 境界2 {:?}",answer);
}
