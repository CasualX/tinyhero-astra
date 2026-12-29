// Intersect the reflected view ray with the ceiling. Each pair of tubes
// is broken into fixtures, with a much wider blur around the glass.
vec3 galleryTile(vec3 p,float white){
	vec2 uv=fract(p.xy);
	vec2 edge=min(uv,1.-uv);
	float seam=min(edge.x,edge.y);
	float aa=max(.005,.45*fwidth(seam));
	vec3 base=mix(vec3(.032,.024,.094),vec3(.79,.80,.83),white);
	float polish=noise(p.xy*3.1);
	vec2 slope=(p.xy-u_eye.xy)/max(1.,u_eye.z-p.z);
	vec2 q=galleryAxis*(p.xy+6.6*slope);
	float row=floor(q.x/7.);
	vec2 local=fract(q/vec2(7.,8.)+vec2(0.,row*.41))-.5;
	float along=abs(local.y)*8.;
	float d=abs(abs(local.x*7.+.028*(polish-.5))-.173);
	vec3 neon=mix(aqua,rose,mod(row,2.));
	float strip=(1.-smoothstep(.028,.127,d))*(1.-smoothstep(2.07,2.24,along));
	float blur=1./(1.+d*d*5.+pow(max(0.,along-1.8),2.)*4.);
	float pulse=.86+.14*cos(.83*u_time+row*2.7+q.y*.3);
	vec3 sheen=(neon*(.29*blur+.24*strip)+.13*strip)*pulse;
	base+=sheen*(1.-.56*white)*(.74+.41*polish);
	// Polished vinyl catches a softer, darker image than ice. The
	// sand and card masks are composited on top of this coat.
	vec4 mirror=reflection(vec2(polish-.5,0.));
	float gloss=mix(.34,.22,white)*(1.-smoothstep(.06,.12,abs(p.z)));
	base=base*(1.-gloss*mirror.a)+gloss*mirror.rgb*vec3(.88,.82,1.);
	base*=.65+.35*smoothstep(.004-aa,.014+aa,seam);
	return base+vec3(.14,.16,.29)*(1.-smoothstep(.0,.018+aa,abs(seam-.023)));
}

// On curves, the original track tiles include some of the checker floor.
// Use the atlas palette to separate steel (#777), gold (#f90) and floor.
vec3 galleryTrack(vec3 paint){
	vec3 tile=galleryTile(pos,step(.5,paint.r));
	ivec3 ink=ivec3(paint*255.+.5);
	if(ink==ivec3(255) || ink==ivec3(85) || ink==ivec3(0)) return tile;
	float wave=.5+.5*cos(dot(pos.xy,vec2(.74,-.86))-2.75*u_time);
	if(ink==ivec3(255,153,0)) return mix(vec3(1.22,.67,.04),vec3(1.7,1.24,.33),wave);
	if(ink==ivec3(119)) return mix(vec3(.18,.48,.78),vec3(.54,1.44,1.62),pow(wave,6.));
	return paint;
}

void galleryLight(inout vec3 result,vec3 base,vec3 n,int material,float lit){
	vec3 wash=galleryWash(pos);
	float facing=.42+.58*max(0.,n.z);
	result+=wash*(base*.86+.16)*facing*(.55+.45*lit);
	if(material==0 || material==19 || material==20){
		vec3 r=reflect(normalize(pos-u_eye),n);
		result+=galleryRim(r)*(.15+.19*base);
		if(material==0){
			// A running highlight passes through the light pipes on
			// the cabinet trim and around the table cushions.
			float beat=.5+.5*cos(dot(pos.xy,vec2(.95,1.13))-2.3*u_time);
			result+=smoothstep(.58,1.,surface.y)*(.24+.54*beat*beat*beat)*base;
		}
	}else if(material==1){
		int id=int(color.z+.5);
		if(id==444 || id==339){
			// Cool spill under the cushion. No mirror glaze on the felt.
			float rail=1.-smoothstep(.0,1.35,terrainMask);
			result+=vec3(.005,.12,.15)*rail+base*vec3(.1,.18,.27)*lit;
		}
	}
	vec3 high=max(result-.84,0.);
	result-=high*high/(high+.19);
}
