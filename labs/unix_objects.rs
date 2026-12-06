type Outcome = (Vec<bool>, Vec<usize>);
fn cache(trace: &[usize], capacity: usize) -> Outcome {
    let (mut order, mut hits, mut victims) = (Vec::new(), Vec::new(), Vec::new());
    for &block in trace {
        let hit = order.iter().position(|&b| b == block);
        if let Some(i) = hit {
            order.remove(i);
        } else if order.len() == capacity {
            victims.push(order.remove(0));
        }
        order.push(block);
        hits.push(hit.is_some());
    }
    (hits, victims)
}
fn oracle(trace: &[usize], capacity: usize) -> Outcome {
    let (mut hits, mut victims) = (Vec::new(), Vec::new());
    for (i, block) in trace.iter().enumerate() {
        let mut retained = Vec::new();
        for &x in trace[..i].iter().rev() {
            if !retained.contains(&x) {
                retained.push(x);
                if retained.len() == capacity { break; }
            }
        }
        let hit = retained.contains(block);
        if !hit && retained.len() == capacity {
            victims.push(*retained.last().unwrap());
        }
        hits.push(hit);
    }
    (hits, victims)
}
struct File {
    descriptors: [Option<usize>;3],
    positions: Vec<usize>,
    contents: [char;3],
}
impl File {
    fn open(&mut self,i:usize){
        self.descriptors[i]=Some(self.positions.len());
        self.positions.push(0);
    }
    fn dup(&mut self,i:usize,j:usize){ self.descriptors[j]=self.descriptors[i]; }
    fn close(&mut self,i:usize){ self.descriptors[i]=None; }
    fn read(&mut self,i:usize)->char{
        let at=&mut self.positions[self.descriptors[i].unwrap()];
        if *at==self.contents.len(){ return '-'; }
        let result=self.contents[*at];
        *at+=1;
        result
    }
}
fn check()->usize{
    let mut tested=0;
    for n in 0..=6 {
        for mut code in 0..3usize.pow(n) {
            let mut trace=vec![0; n as usize];
            for b in &mut trace { *b=code%3; code/=3; }
            for capacity in 1..=3 {
                assert_eq!(cache(&trace,capacity),oracle(&trace,capacity));
                tested+=1;
            }
        }
    }
    tested
}
fn main(){
    let (hits,victims)=cache(&[0,1,0,2],2);
    assert_eq!(hits,[false,false,true,false]);
    assert_eq!(victims,[1]);
    let mut f=File{descriptors:[None;3],positions:vec![],contents:['a','b','c']};
    f.open(0); f.open(2); f.dup(0,1);
    let a=f.read(0); f.close(0);
    let output:String=[a,f.read(1),f.read(2)].into_iter().collect();
    assert_eq!(output,"aba");
    assert_eq!(f.read(1),'c'); assert_eq!(f.read(1),'-');
    let bits:String=hits.into_iter().map(|b|if b{'1'}else{'0'}).collect();
    println!("lru_hits={bits}");
    println!("lru_victim={}",victims[0]);
    println!("descriptor_reads={output}");
    println!("exhaustive_cache_cases={}",check());
}
