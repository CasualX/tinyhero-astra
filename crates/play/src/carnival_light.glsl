// Strings of small inset lamps follow the curved guard rail. Use the
// plank coordinate so a row doesn't restart at every chunk boundary.
vec3 railLights(vec3 trim,float u,float v) {
	float index=floor(u);
	float chase=.5+.5*cos(index*1.0472-1.82*u_time);
	float intensity=chase*chase;
	vec3 glass=mix(vec3(1.,.65,.17),vec3(.15,.92,1.),mod(index,2.));
	float d=length(vec2(fract(u)-.5,(v+.5)*.51));
	float spill=max(0.,1.-8.*d*d);
	trim+=glass*spill*spill*.56*intensity;
	// A narrow brass socket keeps the glass legible in the brightest wash.
	trim=mix(vec3(.39,.13,.055),trim,smoothstep(.094,.13,d));
	vec3 bulb=glass*(.65+.55*intensity);
	bulb+=(.17+.54*intensity)*(1.-smoothstep(.025,.081,d));
	return mix(bulb,trim,smoothstep(.055,.091,d));
}

void carnivalLight(inout vec3 result,vec3 base,vec3 n,int material,float lit) {
	vec3 stage=stageLight(pos);
	float facing=.24+.76*max(n.z,0.);
	vec3 light=stage*facing*(.33+.67*lit);
	result+=light*(base*.79+.21);
	// Painted squares and glossy vinyl pick up a reflection of the
	// overhead fixtures. Leave the velvet carpet matte.
	if(material==17 || material==18 || (material==1 && pos.z>2.)) {
		vec3 view=normalize(u_eye-pos);
		vec3 reflected=reflect(-view,n);
		float glint=pow(max(0.,dot(reflected,vec3(-.25,-.52,.816))),28.);
		result+=light*glint*.49;
	}
	// Roll off the glare before the planks and tile highlights clip.
	vec3 hot=max(result-.82,0.);
	result-=hot*hot/(hot+.18);
	if(material==18 && color.z<.5 && surface.z<.17) {
		result=railLights(result,surface.w,surface.z);
	}
}
