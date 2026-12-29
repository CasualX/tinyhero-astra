// The travelling highlight is evaluated on the swept surface. Use the
// normal across the stream so there's no seam around the tube.
vec4 waterJet(){
	vec3 n=normalize(normal);
	float side=dot(n,vec3(0.,-u_view.z,u_view.y));
	float facing=max(0.,dot(n,u_view));
	float d=uv.x-u_time*7.7;
	float churn=noise(vec2(d*2.2,side*3.1));
	float thread=noise(vec2(d*4.2,side*8.+churn));
	float wave=side+.24*(churn-.5)+.08*(thread-.5);
	vec3 c=mix(vec3(.028,.29,.72),vec3(.11,.87,1.),smoothstep(-.84,.30,wave));
	c+=vec3(.23,.18,.12)*smoothstep(.57,.85,thread);
	float line=1.-smoothstep(.045,.29,abs(wave-.46));
	float glints=smoothstep(.55,.79,thread)*smoothstep(.2,.82,uv.y);
	c=mix(c,vec3(.89,1.,1.),max(line*(.61+.38*churn),glints));
	c=mix(c,vec3(.56,.95,1.),.86*(1.-smoothstep(.18,.48,facing)));
	return vec4(c,1.);
}

// Thin, translucent water lets the checkerboard and racetrack show
// through. The pool in 5-3 only needs the moving wave fronts.
vec4 puddle(){
	float age=tint.x, flow=tint.y, pool=tint.z;
	vec2 p=uv-vec2(.115,0.);
	float edge=noise(worldPos.xy*3.5);
	float scatter=noise(worldPos.xy*9.);
	float r=length(p)+.21*(edge-.5)+.068*(scatter-.5);
	float dist=length(uv*vec2(1.27,1.))+.065*(scatter-.5);
	float front=fract(dist*2.85-age*2.9);
	float ring=1.-smoothstep(.026,.11,abs(front-.49));
	float wave=ring*(1.-smoothstep(.13,.86,dist))*(.48+.52*edge);
	float foam=(1.-smoothstep(.11,.32,dist))*(.55+.45*scatter)*flow;
	float rim=1.-smoothstep(.009,.049,abs(r-.662));
	float wet=1.-smoothstep(.65,.705,r);
	float highlight=noise(worldPos.xy*vec2(2.7,12.)+vec2(-age*1.5,edge));
	float glitter=smoothstep(.62,.85,highlight)*wet;
	float shine=max(glitter*.83,rim*(.25+.75*edge))*(1.-pool);
	vec3 c=mix(vec3(.018,.36,.83),vec3(.12,.77,1.),edge);
	c=mix(c,vec3(.84,1.,1.),clamp(shine+wave+foam,0.,1.));
	float alpha=max((1.-pool)*wet*.46,max(shine,max(wave,foam)));
	return vec4(c,alpha*tint.a);
}
