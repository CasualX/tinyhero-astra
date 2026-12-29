// Two banks of long tubes over the arcade. Keep their positions fixed
// in the room while the dimmers slowly crossfade.
const vec3 aqua=vec3(.045,.87,1.);
const vec3 rose=vec3(1.,.055,.46);
const mat2 galleryAxis=mat2(.96,-.28,.28,.96);
vec3 galleryWash(vec3 p){
	vec2 q=galleryAxis*p.xy;
	float dimmer=sin(.63*u_time+q.y*.19);
	float a=.5+.5*cos(.42*q.x+.1*q.y);
	float b=.5+.5*sin(.52*q.y-.11*q.x);
	return aqua*(.105+.32*a*a)*(.87+.13*dimmer)
		+rose*(.12+.41*(1.-a)*(.48+.52*b))*(.88-.12*dimmer);
}

// Highlights wrap around polished toys, including the ball and chrome coils.
vec3 galleryRim(vec3 r){
	vec2 l=vec2(dot(r,vec3(-.91,.0,.41)),dot(r,vec3(.88,.0,.475)));
	vec2 edge=smoothstep(vec2(.64),vec2(.99),l);
	return aqua*edge.x*edge.x+rose*edge.y*edge.y;
}
