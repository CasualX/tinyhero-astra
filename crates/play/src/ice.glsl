// Pairs of shallow cuts. Fade each arc before it reaches the next cell.
float skateMarks(vec2 p){
	vec2 cell=floor(p);
	vec2 q=fract(p)-.5;
	float k=hash(cell);
	float angle=3.14159*hash(cell+7.);
	vec2 along=vec2(cos(angle),sin(angle));
	float x=dot(q,along);
	float cut=dot(q,vec2(-along.y,along.x))+(k-.5)*(.29+1.6*x*x);
	float tips=1.-smoothstep(.11,.47,length(q));
	float width=max(.004,.8*length(fwidth(p)));
	float grooves=1.-smoothstep(.0,width,abs(cut));
	grooves+=.48*(1.-smoothstep(.0,width,abs(cut-.018)));
	return tips*grooves*(.24+.76*hash(cell-2.27))*(.004/width);
}

vec3 ice(vec2 p){
	vec3 eye=normalize(u_eye-pos);
	float cloud=noise(p*.48);
	float frost=noise(p*2.7+.6*cloud);
	float crystals=noise(p*19.);
	float edge=1.-smoothstep(.0,.43,bankDistance()+.22*(frost-.5)+.095*(crystals-.5));
	vec3 base=mix(vec3(.104,.52,.85),vec3(.46,.93,.97),.2+.63*cloud+.19*frost);
	base+=.054*(crystals-.5)+.04*(hash(floor(p*46.))-.5);
	base=mix(base,vec3(.80,.995,1.),edge*(.40+.44*crystals));

	// Reflection coordinates follow the perspective camera. The tiny
	// imperfections in the polished surface stay fixed to the rink.
	vec4 mirror=reflection(vec2(frost,crystals)-.5);
	float strength=(.63+.29*(1.-eye.z))*(1.-.52*edge);
	vec3 tint=vec3(.81,.95,1.);
	vec3 c=base*(1.-strength*mirror.a)+strength*mirror.rgb*tint;

	// Broad ribbons of skylight slip across the ice with the camera.
	float band=dot(p,vec2(.55,.38))+dot(eye.xy,vec2(4.,2.8))+.11*frost;
	float sky=pow(.5+.5*cos(band*2.),9.);
	float glint=pow(.5+.5*cos(band*2.+.72),110.);
	c+=vec3(.19,.18,.13)*(.67*sky+.46*glint)*(.5+frost);
	float tracks=skateMarks(p*.23)+skateMarks(p*.39+10.3);
	c+=vec3(.19,.21,.23)*tracks;
	// Blue light scattered through the frosted margin of the sheet.
	float rim=1.-smoothstep(.04,1.17,bankDistance()+.15*(frost-.5));
	c+=vec3(.005,.145,.22)*rim*(1.-.63*mirror.a);
	return c;
}
