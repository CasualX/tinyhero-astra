float hash(vec2 p) {
	vec3 v=fract(p.xyx*vec3(.1031,.1030,.0973));
	v+=dot(v,v.yzx+33.33);
	return fract((v.x+v.y)*v.z);
}
float noise(vec2 p){
	vec2 i=floor(p);
	vec2 t=fract(p);
	t=t*t*(3.-2.*t);
	return mix(mix(hash(i),hash(i+vec2(1,0)),t.x),mix(hash(i+vec2(0,1)),hash(i+1.),t.x),t.y);
}

// Finish IDs follow models::Finish. Fade the fine stipple and veins when
// the local texture footprint gets too small to resolve on screen.
vec3 modelPaint(vec3 c,vec2 uv,int finish){
	float footprint=max(length(dFdx(uv)),length(dFdy(uv)));
	float fine=1.-smoothstep(.023,.055,footprint);
	float broad=noise(uv*5.7);
	float grit=noise(uv*17.+3.7);
	float fleck=hash(floor(uv*29.));
	float tone=.19*(broad-.5)+.16*(grit-.5)+fine*.16*(fleck-.5);
	vec3 accent=vec3(0.);
	if(finish==1){
		// Side veins sweep out towards the tip from a pale central fold.
		float side=abs(uv.y);
		float phase=(uv.x-.69*side+.024*grit)*6.8;
		float line=abs(fract(phase)-.5);
		float vein=1.-smoothstep(.025,.19,line);
		float rib=1.-smoothstep(.006,.035,side);
		tone+=fine*(.15*vein-.08*smoothstep(.22,.45,line))-.024;
		accent=vec3(.12,.088,.012)*(rib+.57*vein+.69*smoothstep(.74,.97,grit))*fine;
	}else if(finish==2){
		// Fibrous streaks and little dark notches under the bark lips.
		float fiber=noise(uv*vec2(19.,4.)+broad*.43);
		tone+=.35*(fiber-.5)-.20*(1.-smoothstep(.13,.33,fiber));
	}else if(finish==3){
		// Broken growth lines around the crown of each shell plate.
		float ring=length(uv)+.036*(grit-.5);
		float band=1.-smoothstep(.005,.032,abs(ring-.127));
		tone-=.065*band*fine;
		accent=vec3(0.,-.11,-.04)*(band+smoothstep(.62,.88,grit));
	}else if(finish==4){
		// Islands of darker skin with warm highlights at their edges.
		float scale=noise(uv*6.2+grit*.16);
		tone=.72*tone-.145*(1.-smoothstep(.19,.30,scale));
		accent=vec3(.13,.095,.025)*smoothstep(.75,.86,scale);
	}else if(finish==5){
		// Broken toasted crust and small air pockets in the crumb.
		float crust=noise(uv*3.4+grit*.22);
		float cracks=1.-smoothstep(.012,.068,abs(crust-.52));
		tone+=.34*(grit-.5)+.22*(fleck-.5)-.38*cracks-.22*smoothstep(.71,.91,grit);
	}else if(finish==7){
		float hide=noise(uv*vec2(12.,21.)+.68*broad);
		tone+=.18*(hide-.5)-.14*(1.-smoothstep(.06,.32,hide));
	}else if(finish==8){
		// The grain bows around a knot in each length of sawn timber.
		vec2 knot=vec2(fract(uv.x+.5)-.5,mod(uv.y,3.)-1.5);
		knot.x+=.13*noise(floor(uv+.5))-.065;
		float eye=length(knot*vec2(1.,.34));
		float growth=uv.x+.038*noise(uv*vec2(3.,1.))+.065*exp(-eye*12.);
		float fiber=noise(vec2(growth*41.,uv.y*1.6));
		tone+=.42*(fiber-.5)-.39*(1.-smoothstep(.018,.055,eye));
		tone+=fine*.067*sin(growth*122.+grit);
	}else{
		// Leave polished pale details (eyes, teeth, highlights) clean.
		tone*=1.-.86*smoothstep(.58,.94,min(c.r,min(c.g,c.b)));
	}
	return max(vec3(0.),c*(1.+tone)+accent);
}
