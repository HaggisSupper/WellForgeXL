//! v11.1 shadow sweep. Case-major output order is specified in `docs/BHA_V12.md`.
use std::fmt::Write as _;
use anyhow::{Result,ensure,Error};
use serde::Deserialize;
use std::{fs,path::Path};
use wellforge_bha_static::contact_v12::{Element,solve,sample};
use super::{hash,write_atomic,write_pretty};
type V=[f64;3];
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input{
    version:u32,coarse:Vec<Element>,fine:Vec<Element>,bore:Vec<V>,axes:[V;3],
    loads:[f64;3],stations:[[f64;2];3],side:f64,base:f64,rho:f64,arc:f64,limits:[f64;6]
}
fn dot(a:V,b:V)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn norm(a:V)->f64{dot(a,a).sqrt()}
fn unit(a:V)->V{let h=norm(a);a.map(|x|x/h)}
fn case(input:&Input,load:f64,deg:f64)->Result<Vec<f64>>{
    let [ax,high_side,right_side]=input.axes;
    let [gap,force,mesh,angle,bit,pivot]=input.limits;
    let rot=deg.to_radians();
    let (sin,cos)=(deg+input.base).to_radians().sin_cos();
    let lateral:V=std::array::from_fn(|i|high_side[i]*cos+right_side[i]*sin);
    let mut lo=solve(&input.coarse,load,rot,input.rho,pivot).map_err(Error::msg)?;
    let mut hi=solve(&input.fine,load,rot,input.rho,pivot).map_err(Error::msg)?;
    let mut delta=0_f64;
    let mut checks=Vec::new();
    for (i,&[bx,by,radius]) in input.bore.iter().enumerate(){
        let station=f64::from(u32::try_from(i)?)/10.;
        let coarse=sample(&input.coarse,&lo,station);
        let fine=sample(&input.fine,&hi,station);
        let clear=|tip:[f64;5]|12.*(radius-tip[4]/2.-(tip[0]-bx).hypot(tip[1]-by));
        lo.clearance=lo.clearance.min(clear(coarse));hi.clearance=hi.clearance.min(clear(fine));
        delta=delta.max(12.*(coarse[0]-fine[0]).hypot(coarse[1]-fine[1]));
        if i>0 && i%500==0{checks.extend([fine[0],fine[1],coarse[0],coarse[1]]);}
    }
    let tangent=|point:&wellforge_bha_static::contact_v12::Solution,back:usize|{
        let i=point.xy.nrows()-1-back;unit([point.xy[(i,0)],point.xy[(i,1)],1.])
    };
    let tip=tangent(&hi,0);let prior=tangent(&hi,2);
    let diff=dot(tip,tangent(&lo,0)).clamp(-1.,1.).acos().to_degrees();
    let cosine=dot(tip,prior);let normal:V=std::array::from_fn(|i|tip[i]*cosine-prior[i]);
    let curvature=if norm(normal)<1e-12{0.}else{norm(normal).atan2(cosine)/(input.fine[input.fine.len()-1][1]*(1./tip[2]+1./prior[2])/2.)};
    let path:V=if curvature==0.{tip.map(|t|t*input.arc)}else{
        let fine=input.arc*curvature;
        std::array::from_fn(|i|(tip[i]*fine.sin()+unit(normal)[i]*2.*(fine/2.).sin().powi(2))/curvature)
    };
    let mut points=[[0.;2];3];
    for (point,[station,od]) in points.iter_mut().zip(input.stations){
        let [first_x,first_y,dx,dy,_]=sample(&input.fine,&hi,station);
        let axis=unit([dx,dy,1.]);
        let radius=unit(std::array::from_fn(|i|lateral[i]-dot(lateral,axis)*axis[i]));
        let surface=std::array::from_fn(|i|[first_x,first_y,station][i]+od*input.side*radius[i]/2.);
        *point=[dot(ax,surface),dot(lateral,surface)];
    }
    let [[first_x,first_y],[second_x,second_y],[third_x,third_y]]=points;
    let (dx,dy)=(second_x-first_x,second_y-first_y);
    let (last_x,last_y)=(third_x-second_x,third_y-second_y);
    let den=dx.hypot(dy)*last_x.hypot(last_y)*(dx+last_x).hypot(dy+last_y);
    ensure!(dx>1e-6 && last_x>1e-6 && den>1e-12,"invalid DAT fit");
    let dat=(2.*(dx*last_y-dy*last_x)/den).to_degrees()*100.;
    let pr=lo.gap.max(hi.gap);let fr=lo.force.max(hi.force);
    let left=lo.reactions[lo.reactions.len()-1];let right=hi.reactions[hi.reactions.len()-1];
    ensure!(delta<=mesh && diff<=angle && lo.clearance.min(hi.clearance)>=-gap && pr<=gap && fr<=force && (left-right).abs()<=bit,"convergence failed at {load} klbf / {deg} degrees");
    let mut row=vec![delta,diff,lo.clearance,hi.clearance,pr,fr,left,right,12.*dot(high_side,path),12.*dot(right_side,path),dat.abs(),dat*cos,dat*sin];
    row.extend(checks);
    for sol in [lo,hi]{
        for i in 0..sol.xy.nrows(){row.extend([sol.xy[(i,0)],sol.xy[(i,1)]]);}
        row.extend(sol.reactions);
    }
    ensure!(row.iter().all(|high_side|high_side.is_finite()),"nonfinite output");
    Ok(row)
}
fn sweep(q:&Input)->Result<Vec<Vec<f64>>>{
    ensure!(q.version==12 && q.bore.len()==2001 && q.rho>0. && q.arc>0. && q.side.abs().to_bits()==1_f64.to_bits() && q.limits.iter().all(|x|*x>0.),"invalid sweep controls");
    ensure!(q.stations.iter().all(|[z,d]|(0. ..=200.).contains(z)&&*d>0.) && q.stations.windows(2).all(|v|v[0][0]<v[1][0]),"invalid stations");
    ensure!(q.bore.iter().all(|r|r[2]>0.) && [&q.coarse,&q.fine].iter().all(|g|g.last().is_some_and(|e|(e[0]-200.).abs()<1e-8)),"invalid bore or length");
    for (i,&axis) in q.axes.iter().enumerate(){
        ensure!((norm(axis)-1.).abs()<1e-8 && q.axes[..i].iter().all(|&v|dot(v,axis).abs()<1e-8),"invalid frame");
    }
    let mut rows=Vec::new();
    for w in q.loads{for i in 0..8{rows.push(case(q,w,f64::from(i*45))?);}}
    Ok(rows)
}
fn compare(rows:&[Vec<f64>],expected:&[Vec<f64>])->Result<f64>{
    ensure!(rows.len()==24 && expected.len()==24,"expected 24 cases");
    let mut worst=0_f64;
    for (i,(r,e)) in rows.iter().zip(expected).enumerate(){
        ensure!(r.len()==e.len() && r.len()>=29,"case {i} width");
        for (j,(a,b)) in r.iter().zip(e).enumerate(){
            let err=(a-b).abs();
            ensure!(err<=1e-6,"case {i}, field {j}: expected {b}, got {a}");
            worst=worst.max(err);
        }
    }
    Ok(worst)
}
pub(super) fn run(input:&Path,reference:&Path,output:&Path,table:&Path)->Result<()>{
    ensure!(input!=output && input!=table && reference!=output && reference!=table && output!=table && !output.exists() && !table.exists(),"use fresh output paths");
    let raw=fs::read(input)?;let baseline=fs::read(reference)?;
    let q:Input=serde_json::from_slice(&raw)?;
    let rows=sweep(&q)?;
    let worst=compare(&rows,&serde_json::from_slice::<Vec<Vec<f64>>>(&baseline)?)?;
    let mut data=String::new();
    for (i,r) in rows.iter().enumerate(){
        write!(data,"{}\t{}\t{}",i+1,q.loads[i/8],(i%8)*45)?;
        for v in &r[..13]{data.push('\t');data.push_str(&v.to_string());}
        data.push('\n');
    }
    let report=serde_json::json!({"version":12,"request":hash(&raw),"reference":hash(&baseline),"table":hash(data.as_bytes()),"max_abs_error":worst,"rows":rows});
    write_pretty(output,&report)?;
    write_atomic(table,data.as_bytes())?;
    println!("24/24 parity, worst absolute difference {worst:e}");
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn regression()->Result<()>{
        let mut q:Input=serde_json::from_str(include_str!("../tests/v12/input.json"))?;
        let mut reference:Vec<Vec<f64>>=serde_json::from_str(include_str!("../tests/v12/reference.json"))?;
        let rows=sweep(&q)?;
        assert_eq!(rows.iter().map(Vec::len).sum::<usize>(),10536);
        compare(&rows,&reference)?;
        reference[23][438]+=0.001;
        assert!(compare(&rows,&reference).is_err());
        reference.pop();assert!(compare(&rows,&reference).is_err());
        q.limits[1]=1e-10;assert!(sweep(&q).is_err());
        q.fine[0][1]=0.;assert!(sweep(&q).is_err());
        q.stations.swap(0,1);assert!(sweep(&q).is_err());
        Ok(())
    }
}
