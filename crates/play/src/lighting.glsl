// Horizontal shadow offset and the corresponding direction to the light.
uniform vec2 u_sun_slope;
uniform vec3 u_ambient;
uniform vec3 u_direct;
uniform vec2 u_shadow_center;
uniform sampler2D u_shadow;

vec3 shadowCoords(vec3 p){
	return vec3((p.xy+u_sun_slope*p.z-u_shadow_center)/64.+.5,.5-p.z*.05);
}
vec3 keyLight(){
	return normalize(vec3(-u_sun_slope,1.));
}

// Local firelight from a detonating castle charge. The hot center
// falls off quickly, leaving a much softer orange wash on the walls.
uniform vec4 u_blast_light;
vec3 blastLight(vec3 p){
	if(u_blast_light.w<=0.) return vec3(0.);
	vec3 d=p-u_blast_light.xyz;
	float r2=dot(d,d);
	float power=u_blast_light.w*max(0.,1.-r2/49.)/(1.+r2*.25);
	return vec3(1.,.34,.055)*power + vec3(.12,.22,.21)*max(0.,power-1.);
}
