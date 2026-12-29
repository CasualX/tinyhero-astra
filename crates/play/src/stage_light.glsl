// Each lamp wanders a little within its moving bay. Keep the soft edge
// inside the bay so neighbouring lamps never cut each other off.
float stageBeam(vec2 bay,float time) {
	vec2 cell=floor(bay);
	float phase=6.283*hash(cell);
	vec2 pan=vec2(.124,.081)*sin(vec2(time,.73*time)+vec2(phase,phase+1.57));
	vec2 d=(fract(bay)-.5-pan)*vec2(2.74,2.44);
	return 1.-smoothstep(.10,1.,dot(d,d));
}

vec3 stageLight(vec3 p) {
	// Sweep the two banks in opposite arcs. Move the grid before choosing
	// a lamp so its pool can travel across the floor without popping.
	vec2 grid=mat2(.96,-.28,.28,.96)*p.xy/vec2(14.,12.);
	float a=.52*u_time;
	float b=.39*u_time;
	vec2 warm=vec2(.37*sin(a),.22*cos(a));
	vec2 cool=vec2(-.26*cos(b),-.31*sin(b));
	// Elevated tiles catch the tilted beams closer to their fixtures.
	float key=stageBeam(grid+.5+vec2(.026,.015)*p.z-warm,.43*u_time);
	float fill=stageBeam(grid-vec2(.018,.012)*p.z-cool,-.31*u_time);
	return vec3(.56,.41,.235)*key+vec3(.07,.235,.29)*fill;
}
