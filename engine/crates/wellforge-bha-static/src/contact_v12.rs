//! Two-plane static contact replay. All lengths in ft, forces in klbf.
//! Reuse the parent beam matrices in a consistent engineering unit system.
use super::{element_matrices, geometric_stiffness};
use nalgebra::DMatrix;

/// End, length, bore ID, OD, EI, curvature XY, load XY, constraint radius, bore XY.
pub type Element = [f64; 12];
/// Displacement and slope pairs plus normal support magnitudes in lbf.
pub struct Solution {
    /// Interleaved displacement and slope by axis.
    pub xy: DMatrix<f64>,
    /// Nodal reactions, lbf.
    pub reactions: Vec<f64>,
    /// Maximum constraint residual, inches.
    pub gap: f64,
    /// Maximum update residual, lbf.
    pub force: f64,
    /// Minimum physical clearance, inches.
    pub clearance: f64,
}
/// Reproduce the legacy 180 projections for one mesh and rotation.
///
/// # Errors
/// Reject invalid geometry, unstable systems and nonfinite results.
pub fn solve(g: &[Element], wob:f64, angle:f64, rho:f64, pivot:f64)->Result<Solution,&'static str>{
    let n=g.len()*2;
    if !(4..=112).contains(&n) || !(rho>0. && wob>=0. && pivot>0.) || !angle.is_finite(){return Err("invalid controls")}
    let (sin,cos)=angle.sin_cos();
    let mut k=DMatrix::<f64>::zeros(n,n);
    let mut f=DMatrix::<f64>::zeros(n,2);
    let mut prev=0.;
    for (i,&[end,h,id,od,ei,j,l,x,y,r,_,_]) in g.iter().enumerate(){
        if !g[i].iter().all(|v|v.is_finite()) || h<=0. || (end-prev-h).abs()>1e-8 || ei<=0. || od<=0. || od>id || r<0. || r>(id-od)/2.+1e-9{return Err("invalid element")}
        prev=end;
        let (ke,_)=element_matrices(h,ei,0.);
        let kg=geometric_stiffness(h,wob);
        for row in 0..4{
            let Some(p)=(2*i+row).checked_sub(2) else{continue};
            for col in 0..4{
                if let Some(q)=(2*i+col).checked_sub(2){k[(p,q)]+=ke[row][col]-kg[row][col];}
            }
            for (b,(load,bend)) in [(x,j*cos-l*sin),(y,j*sin+l*cos)].into_iter().enumerate(){
                let moment=ei*bend-h*h*load/12.;
                f[(p,b)]+= [h*load/2.,-moment,h*load/2.,moment][row];
            }
        }
    }
    let free_factor=k.clone().cholesky().ok_or("unstable stiffness")?;
    if free_factor.l().diagonal().iter().any(|d|d*d<=pivot){return Err("weak stiffness pivot")}
    let free=free_factor.solve(&f);
    let active=g.iter().enumerate().any(|(i,e)|(free[(2*i,0)]-e[10]).hypot(free[(2*i,1)]-e[11])>e[9]+1e-12);
    let mut z=DMatrix::<f64>::zeros(n,2);
    for (i,e) in g.iter().enumerate(){
        k[(2*i,2*i)]+=rho;
        for b in 0..2{z[(2*i,b)]=if active{e[10+b]}else{free[(2*i,b)]};}
    }
    let factor=k.cholesky().ok_or("contact stiffness")?;
    let mut u=DMatrix::<f64>::zeros(n,2);
    let mut out=Solution{xy:f.clone(),reactions:vec![0.;g.len()],gap:0.,force:0.,clearance:f64::INFINITY};
    for _ in 0..180 {
        out.xy=factor.solve(&(&f+(&z-&u)*rho));
        out.gap=0.;out.force=0.;out.clearance=f64::INFINITY;
        for (i,e) in g.iter().enumerate(){
            let p=2*i;
            let d=[0,1].map(|b|out.xy[(p,b)]+u[(p,b)]-e[10+b]);
            let scale=(e[9]/d[0].hypot(d[1]).max(1e-20)).min(1.);
            let mut dz=[0.;2];let mut err=[0.;2];
            for b in 0..2{
                let v=e[10+b]+d[b]*scale;
                dz[b]=v-z[(p,b)];z[(p,b)]=v;
                err[b]=out.xy[(p,b)]-v;u[(p,b)]+=err[b];
            }
            out.gap=out.gap.max(12.*err[0].hypot(err[1]));
            out.force=out.force.max(1000.*rho*dz[0].hypot(dz[1]));
            out.reactions[i]=1000.*rho*u[(p,0)].hypot(u[(p,1)]);
            let next=g.get(i+1).unwrap_or(e);
            let rad=(e[2].min(next[2])-e[3].max(next[3]))/2.;
            out.clearance=out.clearance.min(12.*(rad-(out.xy[(p,0)]-e[10]).hypot(out.xy[(p,1)]-e[11])));
        }
    }
    if !out.xy.iter().chain(out.reactions.iter()).all(|x|x.is_finite()){return Err("nonfinite solve")}
    Ok(out)
}
/// Hermite profile at clamp-local axial coordinate z. Returns X,Y, slopes and OD.
#[must_use]
pub fn sample(g:&[Element],o:&Solution,z:f64)->[f64;5]{
    let i=g.partition_point(|e|e[0]<=z).min(g.len()-1);
    let h=g[i][1];let t=1.+(z-g[i][0])/h;
    let mut v=[0.;5];v[4]=g[i][3];
    for b in 0..2{
        let a=if i==0{0.}else{o.xy[(2*i-2,b)]};
        let l=if i==0{0.}else{o.xy[(2*i-1,b)]};
        let r=o.xy[(2*i,b)];let s=o.xy[(2*i+1,b)];
        v[b]=a+(r-a)*t*t*(3.-2.*t)+h*t*(1.-t)*((1.-t)*l-t*s);
        v[b+2]=(r-a)*6.*t*(1.-t)/h+l*(1.-4.*t+3.*t*t)+s*t*(3.*t-2.);
    }
    v
}
