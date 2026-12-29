// The keep is built on a single bond. Use world coordinates on both
// faces of a corner, even when the fields on either side differ in height.
vec3 ashlar(vec3 p,vec3 n){
	bool cap=abs(n.z)>.72;
	vec2 uv=cap?p.xy:vec2(abs(n.x)>.5?p.y:p.x,p.z);
	vec2 spacing=cap?vec2(1.25,.84):vec2(.94,.485);
	float grain=noise(uv*16.);
	float fleck=hash(floor(uv*36.));
	vec2 tile=uv/spacing;
	tile.x+=.5*mod(floor(tile.y),2.);
	vec2 cell=floor(tile);
	float seed=hash(cell);
	vec2 local=(fract(tile)-.5)*spacing;
	vec2 edge=spacing*.5-abs(local);
	float cut=min(min(edge.x,edge.y),.72*(edge.x+edge.y)-.025-.032*seed);
	cut+=.029*(grain-.5)+.011*(fleck-.5);
	float stone=smoothstep(.002,.027,cut);
	float wash=noise(uv*2.7+seed*3.);
	float rim=1.-smoothstep(.021,.065,cut);
	vec3 tint=mix(vec3(.48,.46,.58),vec3(.69,.66,.72),seed);
	tint*=.83+.23*wash+.13*grain+.07*(fleck-.5);
	tint*=1.+rim*(edge.x<edge.y?-.16*sign(local.x):(cap?-.22:.26)*sign(local.y));
	tint=mix(vec3(.205,.172,.266),tint,stone);
	return cap?tint*1.08:tint*(.70+.30*smoothstep(0.,.86,p.z));
}

// Continue the inlaid parquet beneath the carriages. A single pattern
// in world space also connects the half tiles bordering the halls.
vec3 parquet(vec2 p){
	vec2 cell=floor(p);
	vec2 local=fract(p);
	vec2 edge=min(local,1.-local);
	float seam=min(edge.x,edge.y);
	vec2 q=abs(mod(p,2.)-1.);
	vec2 uv=vec2(q.x+q.y,q.x-q.y);
	float strip=floor(uv.x*3.);
	float cut=abs(fract(uv.x*3.)-.5);
	float stain=hash(cell+strip*.45);
	float grain=noise(uv*vec2(34.,3.8)+stain*2.7);
	vec3 wood=mix(vec3(.64,.31,.19),vec3(.93,.61,.32),.18+.45*mod(strip,2.)+.34*stain);
	wood*=.86+.25*grain+.11*hash(floor(p*32.));
	wood*=1.-.29*smoothstep(.417,.50,cut);
	wood=mix(wood,vec3(.93,.66,.36),1.-smoothstep(.017,.039,seam));
	return wood*(.58+.42*smoothstep(0.,.019,seam));
}

vec3 royalTile(vec2 p){
	vec2 q=abs(fract(p)-.5);
	float d=q.x+q.y;
	float border=min(.50-q.x,.50-q.y);
	float enamel=.8+.24*noise(p*6.)+.1*hash(floor(p*34.));
	vec3 base=mix(vec3(.115,.19,.38),vec3(.21,.51,.84),smoothstep(.02,.175,border));
	float gold=1.-smoothstep(.006,.025,abs(d-.43));
	base=mix(base,vec3(.91,.67,.37),gold);
	base=mix(base,vec3(.1,.23,.49),1.-smoothstep(.21,.265,d));
	return base*enamel*(.67+.33*smoothstep(.0,.026,border));
}
