// A rolling pocket of burning gas. Move the fine detail faster than the
// billows so the hot fissures keep changing as the smoke lifts.
vec4 fireball(vec2 p,vec4 params){
	float r=length(p);
	if(r>=1.) discard;
	float age=params.x;
	vec2 q=p*2.78+params.y*vec2(1.,.61)+vec2(0.,age*1.35);
	vec2 curl=vec2(noise(q+age),noise(q-7.3-age))-.5;
	q+=curl*1.15;
	mat2 octave=mat2(1.64,1.23,-1.23,1.64);
	float clouds=.40*noise(q);
	q=octave*q+age;
	clouds+=.27*noise(q);
	q=octave*q+age*1.7;
	clouds+=.16*noise(q);
	q=octave*q-age*2.3;
	clouds+=.11*noise(q)+.06*noise(octave*q);
	float d=.75-r+.86*(clouds-.5);
	float alpha=smoothstep(-.13,.14,d)*(1.-smoothstep(.85,1.,r));
	// Light the soot from above. As it cools, the last orange flecks
	// are visible through tears in the outer skin.
	float shade=clamp(.24-.29*p.y+1.5*(clouds-.48)+.17*r,0.,1.);
	vec3 smoke=mix(vec3(.055,.037,.075),vec3(.39,.34,.39),shade);
	float h=params.z+.36*(.42-r)+2.05*(clouds-.5);
	vec3 c=mix(smoke,vec3(.74,.092,.012),smoothstep(.0,.31,h));
	c=mix(c,vec3(1.,.38,.026),smoothstep(.24,.55,h));
	c=mix(c,vec3(1.,.82,.21),smoothstep(.47,.80,h));
	c=mix(c,vec3(1.,.99,.84),smoothstep(.72,1.1,h));
	return vec4(c,params.w*alpha);
}
