void plazaLight(inout vec3 result,vec3 base,vec3 n,int material,float lit){
	vec2 projected=pos.xy+u_sun_slope*pos.z;
	float opening=canopy(projected);
	// Most of the overhanging branches stop at the bank. Let the center
	// of the river reflect open sky without a hard change at the shoreline.
	if(material==2) opening=mix(opening,1.,.68*smoothstep(.08,.94,bankDistance()));
	float sun=lit*opening;
	// Broad, cool green shade under the canopy. Keep the existing
	// contact shadows and the lights in the cave mouths intact.
	result*=mix(vec3(1.),vec3(.67,.81,.96),lit*(1.-opening));
	result+=vec3(.004,.024,.021)*(1.-sun);
	result+=vec3(.117,.067,.017)*base*sun*max(0.,n.z);

	vec3 view=normalize(u_eye-pos);
	vec3 light=keyLight();
	if(material==0 && abs(surface.x+1.)<.5){
		// Yellow-green light spilling through the thin edges of palm leaves.
		float rim=1.-abs(dot(n,view));
		float facing=max(0.,dot(n,light));
		result+=vec3(.44,.31,.043)*sun*rim*rim*(.4+.6*facing);
	}else if(material==10 || material==11){
		float edge=max(0.,dot(n,normalize(light+view)));
		result+=vec3(.22,.13,.035)*sun*pow(edge,9.);
	}else if(material==2){
		// Short gold flashes on the moving, sun-facing crests.
		float path=dot(reflect(-view,n),light);
		float wave=noise(pos.xy*vec2(2.8,14.)+u_time*vec2(.67,-.94));
		float glint=smoothstep(.74,.96,wave)*smoothstep(.41,.90,path);
		result+=vec3(.92,.62,.20)*glint*sun;
	}else if(material==7){
		// Sparse amber glints on the oily folds, keeping the pits black.
		float heat=smoothstep(.16,.42,base.r);
		result+=vec3(.18,.055,.006)*heat;
	}
}
