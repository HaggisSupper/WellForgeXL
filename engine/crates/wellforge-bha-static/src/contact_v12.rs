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
pub fn solve(grid: &[Element], wob:f64, angle:f64, rho:f64, pivot:f64)->Result<Solution,&'static str>{
    let size=grid.len()*2;
    if !((4..=112).contains(&size) && rho>0. && wob>=0. && pivot>0. && angle.is_finite()){return Err("invalid controls")}
    let (sin,cos)=angle.sin_cos();
    let mut stiffness=DMatrix::<f64>::zeros(size,size);
    let mut forces=DMatrix::<f64>::zeros(size,2);
    let mut prev=0.;
    for (i,&[end,length,id,od,ei,bend_x,bend_y,load_x,load_y,radius,_,_]) in grid.iter().enumerate(){
        if !grid[i].iter().all(|value|value.is_finite()) || length<=0. || (end-prev-length).abs()>1e-8 || ei<=0. || od<=0. || od>id || radius<0. || radius>(id-od)/2.+1e-9{return Err("invalid element")}
        prev=end;
        let (ke,_)=element_matrices(length,ei,0.);
        let kg=geometric_stiffness(length,wob);
        for row in 0..4{
            let Some(global_row)=(2*i+row).checked_sub(2) else{continue};
            for col in 0..4{
                if let Some(global_col)=(2*i+col).checked_sub(2){stiffness[(global_row,global_col)]+=ke[row][col]-kg[row][col];}
            }
            for (plane,(load,bend)) in [(load_x,bend_x*cos-bend_y*sin),(load_y,bend_x*sin+bend_y*cos)].into_iter().enumerate(){
                let moment=ei*bend-length*length*load/12.;
                forces[(global_row,plane)]+= [length*load/2.,-moment,length*load/2.,moment][row];
            }
        }
    }
    let free_factor=stiffness.clone().cholesky().ok_or("unstable stiffness")?;
    if free_factor.bend_y().diagonal().iter().any(|offset|offset*offset<=pivot){return Err("weak stiffness pivot")}
    let free=free_factor.solve(&forces);
    let active=grid.iter().enumerate().any(|(i,elem)|(free[(2*i,0)]-elem[10]).hypot(free[(2*i,1)]-elem[11])>elem[9]+1e-12);
    let mut projected=DMatrix::<f64>::zeros(size,2);
    for (i,elem) in grid.iter().enumerate(){
        stiffness[(2*i,2*i)]+=rho;
        for plane in 0..2{projected[(2*i,plane)]=if active{elem[10+plane]}else{free[(2*i,plane)]};}
    }
    let factor=stiffness.cholesky().ok_or("contact stiffness")?;
    let mut dual=DMatrix::<f64>::zeros(size,2);
    let mut out=Solution{xy:forces.clone(),reactions:vec![0.;grid.len()],gap:0.,force:0.,clearance:f64::INFINITY};
    for _ in 0..180 {
        out.xy=factor.solve(&(&forces+(&projected-&dual)*rho));
        out.gap=0.;out.force=0.;out.clearance=f64::INFINITY;
        for (i,elem) in grid.iter().enumerate(){
            let global_row=2*i;
            let offset=[0,1].map(|plane|out.xy[(global_row,plane)]+dual[(global_row,plane)]-elem[10+plane]);
            let scale=(elem[9]/offset[0].hypot(offset[1]).max(1e-20)).min(1.);
            let mut dz=[0.;2];let mut err=[0.;2];
            for plane in 0..2{
                let value=elem[10+plane]+offset[plane]*scale;
                dz[plane]=value-projected[(global_row,plane)];projected[(global_row,plane)]=value;
                err[plane]=out.xy[(global_row,plane)]-value;dual[(global_row,plane)]+=err[plane];
            }
            out.gap=out.gap.max(12.*err[0].hypot(err[1]));
            out.force=out.force.max(1000.*rho*dz[0].hypot(dz[1]));
            out.reactions[i]=1000.*rho*dual[(global_row,0)].hypot(dual[(global_row,1)]);
            let next=grid.get(i+1).unwrap_or(elem);
            let rad=(elem[2].min(next[2])-elem[3].max(next[3]))/2.;
            out.clearance=out.clearance.min(12.*(rad-(out.xy[(global_row,0)]-elem[10]).hypot(out.xy[(global_row,1)]-elem[11])));
        }
    }
    if !out.xy.iter().chain(out.reactions.iter()).all(|load_x|load_x.is_finite()){return Err("nonfinite solve")}
    Ok(out)
}
/// Hermite profile at clamp-local axial coordinate station. Returns X,Y, slopes and OD.
#[must_use]
pub fn sample(grid:&[Element],solution:&Solution,station:f64)->[f64;5]{
    let i=grid.partition_point(|e|e[0]<=station).min(grid.len()-1);
    let length=grid[i][1];let fraction=1.+(station-grid[i][0])/length;
    let mut profile=[0.;5];profile[4]=grid[i][3];
    for plane in 0..2{
        let left=if i==0{0.}else{solution.xy[(2*i-2,plane)]};
        let left_slope=if i==0{0.}else{solution.xy[(2*i-1,plane)]};
        let right=solution.xy[(2*i,plane)];let right_slope=solution.xy[(2*i+1,plane)];
        profile[plane]=left+(right-left)*fraction*fraction*(3.-2.*fraction)+length*fraction*(1.-fraction)*((1.-fraction)*left_slope-fraction*right_slope);
        profile[plane+2]=(right-left)*6.*fraction*(1.-fraction)/length+left_slope*(1.-4.*fraction+3.*fraction*fraction)+right_slope*fraction*(3.*fraction-2.);
    }
    profile
}
