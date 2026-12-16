fn main() {
    let mut data=[3,1,4,1,5,9,2,6,5];
    let ops=[[0,1,8],[1,3,7],[0,1,8]];
    let n=data.len();
    let mut width=1;
    while width*width<n { width+=1; }
    let mut sums=vec![0;(n+width-1)/width];
    for i in 0..n { sums[i/width]+=data[i]; }
    let mut answers=vec![];
    for q in 0..ops.len() {
        let mut l=ops[q][1];
        let r=ops[q][2];
        if ops[q][0]==1 {
            sums[l/width]+=r-data[l];
            data[l]=r;
        } else {
            let mut total=0;
            while l<r {
                if l%width==0 && l+width<=r { total+=sums[l/width]; l+=width; }
                else { total+=data[l]; l+=1; }
            }
            answers.push(total);
        }
    }
    println!("区間和 {:?}",answers);
}
