fn mul(a:&[i32], b:&[i32])->Vec<i32> {
    let mut product=vec![0;4];
    for i in 0..2 {
        for j in 0..2 {
            for k in 0..2 { product[2*i+j]+=a[2*i+k]*b[2*k+j]; }
        }
    }
    product
}

fn main() {
    let mut base=vec![1,1,1,0];
    let mut exp=8;
    let mut result=vec![1,0,0,1];
    while exp>0 {
        if exp%2==1 { result=mul(&result,&base); }
        exp/=2;
        if exp>0 { base=mul(&base,&base); }
    }
    println!("{:?}",result);
}
