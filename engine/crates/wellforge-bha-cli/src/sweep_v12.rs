//! v11.1 shadow sweep. Case-major output order is specified in docs/BHA_V12.md.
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
fn case(q:&Input,w:f64,deg:f64)->Result<Vec<f64>>{
    let [ax,x,y]=q.axes;
    let [gap,force,mesh,angle,bit,pivot]=q.limits;
    let rot=deg.to_radians();
    let (s,c)=(deg+q.base).to_radians().sin_cos();
    let m:V=std::array::from_fn(|i|x[i]*c+y[i]*s);
    let mut lo=solve(&q.coarse,w,rot,q.rho,pivot).map_err(Error::msg)?;
    let mut hi=solve(&q.fine,w,rot,q.rho,pivot).map_err(Error::msg)?;
    let mut delta=0_f64;
    let mut checks=Vec::new();
    for (i,&[bx,by,r]) in q.bore.iter().enumerate(){
        let z=f64::from(u32::try_from(i)?)/10.;
        let l=sample(&q.coarse,&lo,z);
        let h=sample(&q.fine,&hi,z);
        let clear=|v:[f64;5]|12.*(r-v[4]/2.-(v[0]-bx).hypot(v[1]-by));
        lo.clearance=lo.clearance.min(clear(l));hi.clearance=hi.clearance.min(clear(h));
        delta=delta.max(12.*(l[0]-h[0]).hypot(l[1]-h[1]));
        if i>0 && i%500==0{checks.extend([h[0],h[1],l[0],l[1]]);}
    }
    let tangent=|p:&wellforge_bha_static::contact_v12::Solution,back:usize|{
        let i=p.xy.nrows()-1-back;unit([p.xy[(i,0)],p.xy[(i,1)],1.])
    };
    let v=tangent(&hi,0);let u=tangent(&hi,2);
    let diff=dot(v,tangent(&lo,0)).clamp(-1.,1.).acos().to_degrees();
    let d=dot(v,u);let normal:V=std::array::from_fn(|i|v[i]*d-u[i]);
    let k=if norm(normal)<1e-12{0.}else{norm(normal).atan2(d)/(q.fine[q.fine.len()-1][1]*(1./v[2]+1./u[2])/2.)};
    let path:V=if k==0.{v.map(|t|t*q.arc)}else{
        let h=q.arc*k;
        std::array::from_fn(|i|(v[i]*h.sin()+unit(normal)[i]*2.*(h/2.).sin().powi(2))/k)
    };
    let mut points=[[0.;2];3];
    for (p,[z,od]) in points.iter_mut().zip(q.stations){
        let [a,b,dx,dy,_]=sample(&q.fine,&hi,z);
        let n=unit([dx,dy,1.]);
        let r=unit(std::array::from_fn(|i|m[i]-dot(m,n)*n[i]));
        let surface=std::array::from_fn(|i|[a,b,z][i]+od*q.side*r[i]/2.);
        *p=[dot(ax,surface),dot(m,surface)];
    }
    let [[a,b],[e,f],[g,h]]=points;
    let (j,l,o,p)=(e-a,f-b,g-e,h-f);
    let den=j.hypot(l)*o.hypot(p)*(j+o).hypot(l+p);
    ensure!(j>1e-6 && o>1e-6 && den>1e-12,"invalid DAT fit");
    let dat=(2.*(j*p-l*o)/den).to_degrees()*100.;
    let pr=lo.gap.max(hi.gap);let fr=lo.force.max(hi.force);
    let left=lo.reactions[lo.reactions.len()-1];let right=hi.reactions[hi.reactions.len()-1];
    ensure!(delta<=mesh && diff<=angle && lo.clearance.min(hi.clearance)>=-gap && pr<=gap && fr<=force && (left-right).abs()<=bit,"convergence failed at {w} klbf / {deg} degrees");
    let mut row=vec![delta,diff,lo.clearance,hi.clearance,pr,fr,left,right,12.*dot(x,path),12.*dot(y,path),dat.abs(),dat*c,dat*s];
    row.extend(checks);
    for sol in [lo,hi]{
        for i in 0..sol.xy.nrows(){row.extend([sol.xy[(i,0)],sol.xy[(i,1)]]);}
        row.extend(sol.reactions);
    }
    ensure!(row.iter().all(|x|x.is_finite()),"nonfinite output");
    Ok(row)
}
fn sweep(q:&Input)->Result<Vec<Vec<f64>>>{
    ensure!(q.version==12 && q.bore.len()==2001 && q.rho>0. && q.arc>0. && q.side.abs()==1. && q.limits.iter().all(|x|*x>0.),"invalid sweep controls");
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
        data.push_str(&format!("{}\t{}\t{}",i+1,q.loads[i/8],(i%8)*45));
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
