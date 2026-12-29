float sandEdge(float depth,float bank,float clump,float grit,float fine){
	return depth-.46 + (.27*(bank-.5)+.22*(clump-.5)+.13*(grit-.5)+.09*(fine-.5))*4.*depth*(1.-depth);
}

// The checker and its specular reflection remain visible between loose
// grains. Sample the sand in world space so the grain continues over seams.
vec3 sandPit(vec3 tile, vec2 p, vec2 uv, int mask){
	ivec4 bits=ivec4(mask) >> ivec4(0,1,3,2);
	vec4 corners=vec4(bits & 1);
	vec2 rows=mix(corners.xz,corners.yw,uv.x);
	float depth=mix(rows.x,rows.y,uv.y);
	float bank=noise(1.7*p+.72);
	float clump=noise(5.3*p);
	float grit=noise(19.*p);
	float fine=hash(floor(p*42.));
	float edge=sandEdge(depth,bank,clump,grit,fine);
	float falloff=1.-smoothstep(.0,.36,abs(edge));
	float dust=smoothstep(-.4,.05,edge);
	float scattered=smoothstep(.72,.93,grit*.45+fine*.55)*dust;
	float cover=smoothstep(-.06,.07,edge)+.24*dust;
	cover=mix(min(cover,1.),1.,scattered);
	// Soft ridges and sparse shell chips on a bed of ochre and peach.
	float ripple=sin(p.x*7.+p.y*11.+5.*bank+1.4*clump);
	vec3 bed=mix(vec3(.68,.37,.16),vec3(1.,.76,.46),.22+.43*bank+.25*clump+.10*grit);
	bed*=.84+.16*grit+.16*fine+.035*ripple;
	bed+=vec3(.21,.17,.11)*smoothstep(.80,.94,.55*grit+.45*fine);
	bed-=vec3(.18,.16,.12)*(1.-smoothstep(.08,.20,.63*grit+.37*fine));
	// A shallow contact shadow and a narrow, sunlit crest.
	tile*=1.-.36*falloff;
	bed+=vec3(.10,.075,.05)*(1.-smoothstep(0.,.11,abs(edge-.08)));
	return mix(tile,bed,cover);
}

// Signed distance in tile units. The shallow ridges catch light on the
// opposite side of the hollow, like a real indentation in loose sand.
float imprint(vec2 p,float shape){
	if(shape<.5){
		float toe=length((p-vec2(.078,0.))*vec2(.82,1.))-.103;
		float heel=length((p+vec2(.12,0.))*vec2(1.15,1.))-.078;
		return min(toe,heel);
	}
	if(shape<1.5){
		vec2 q=abs(p)-vec2(.146,.119);
		float sole=length(max(q,0.))+min(max(q.x,q.y),0.)-.042;
		return max(sole,.016-abs(abs(p.x)-.064));
	}
	if(shape<2.5){
		float pad=length((p+vec2(.059,0.))*vec2(1.14,.91))-.078;
		float toes=length(vec2(p.x-.05,abs(p.y)-.098))-.042;
		return min(pad,min(toes,length(p-vec2(.106,0.))-.046));
	}
	if(shape<3.5) return abs(length(p)-.245)-.032;
	if(shape<4.5) return length(vec2(max(0.,abs(p.x)-.069),p.y))-.036;
	return max(abs(p.x)-.11,abs(p.y)-.228);
}

vec4 sandPrint(vec2 p,vec2 local,vec4 data){
	float grit=noise(19.*p);
	float fine=hash(floor(p*42.));
	float edge=sandEdge(data.g,noise(1.7*p+.72),noise(5.3*p),grit,fine);
	float d=imprint(local,data.r);
	float aa=clamp(fwidth(d)*.55,.008,.034);
	float light=clamp((dFdx(d)-dFdy(d))*.36/aa,-1.,1.);
	d+=.024*(grit-.5)+.016*(fine-.5);
	float hollow=1.-smoothstep(-aa,aa,d);
	float lip=1.-smoothstep(.0,.034+aa,abs(d-.012));
	vec3 shade=mix(vec3(.23,.095,.044),vec3(1.,.82,.52),lip*(.5+.5*light));
	float alpha=max(hollow*.65,lip*.71)*data.a*smoothstep(-.018,.08,edge);
	return vec4(shade,alpha*(.8+.2*fine));
}
