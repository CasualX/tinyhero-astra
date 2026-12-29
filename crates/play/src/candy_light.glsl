// Facets stay in the sugar as the camera moves. Each catches the broad
// candy-shop skylight from a slightly different angle.
float sugarGlints(vec2 p, vec3 eye) {
	vec2 grid=p*4.;
	vec2 cell=floor(grid);
	float seed=hash(cell);
	vec2 f=abs(fract(grid)-.5+.54*(vec2(hash(cell+4.1),hash(cell-2.7))-.5));
	float a=dot(eye.xy,vec2(.72,.41));
	float facing=1.-smoothstep(.0,.092,abs(seed-.5+.65*a));
	float shine=1.-smoothstep(.0,.136,length(f));
	float crosslight=(1.-smoothstep(.0,.061,min(f.x,f.y)))*(1.-smoothstep(.0,.24,max(f.x,f.y)));
	return facing*(.60*shine+.40*crosslight);
}

void candyLight(inout vec3 result, vec3 base, vec3 n, int material, float lit) {
	if(material==0 && abs(surface.x+13.)<.5){ // Finish::Ice
		// The sky slides across the cut faces. Streaks inside the ice
		// move a little with the eye, while frost stays on the surface.
		vec3 eye=normalize(u_eye-pos);
		vec3 r=reflect(-eye,n);
		float rim=1.-abs(dot(n,eye));
		vec2 grain=pos.xy+pos.z*vec2(.73,-.6);
		float vein=noise(grain*2.6+.24*r.xy);
		float frost=1.-smoothstep(.0,.046,abs(vein-.58));
		float window=pow(max(0.,dot(r,normalize(vec3(-.6,.24,.77)))),22.);
		float ribbon=1.-smoothstep(.0,.13,abs(r.z-.47+.2*r.x));
		result+=base*(.07+.15*vein)+vec3(.18,.46,.58)*rim*rim;
		result+=vec3(.73,.97,1.)*(.46+.54*lit)*(.10*frost+.21*ribbon+.72*window+.93*sugarGlints(grain,eye));
		return;
	}
	if(material==0 && abs(surface.x+14.)<.5){ // Finish::Fondue
		vec3 eye=normalize(u_eye-pos);
		vec2 grain=pos.xy*3.2;
		float stream=noise(grain+vec2(.31,-.17)*(pos.z+u_time*1.6));
		float ripple=sin((pos.z+stream*.27)*11.+u_time*7.);
		vec3 wet=normalize(n+vec3(0.,0.,.16*ripple));
		float shine=pow(max(0.,dot(wet,normalize(eye+keyLight()))),19.);
		result*=.86+.25*stream;
		result+=vec3(.98,.68,.44)*(.36*shine+.075*smoothstep(.86,1.,ripple))*(.4+.6*lit);
		return;
	}
	bool shell=material==0 && abs(surface.x+6.)<.5; // Finish::Candy
	bool icing=material==14 || (material==15 && surface.z<.3 && base.b>.50);
	bool syrup=material==16 || (material==12 && base.r>base.g);
	if(!shell && !icing && !syrup) return;

	vec3 eye=normalize(u_eye-pos);
	vec3 reflection;
	if(syrup){
		// Interrupt the reflected ribbon where the surface folds.
		float fold=noise(pos.xy*vec2(1.7,4.2)+u_time*vec2(.13,-.24));
		float ribbon=1.-smoothstep(.0,.17,abs(eye.y-.26+.51*(fold-.5)));
		reflection=vec3(.21,.156,.132)*ribbon*ribbon*smoothstep(.22,.74,base.r);
	}else{
		float spec=max(0.,dot(n,normalize(eye+keyLight())));
		vec2 grain=pos.xy+pos.z*vec2(.46,-.82);
		float sugar=sugarGlints(grain,eye);
		if(shell){
			// A hard shell has a tight highlight and a cool rim.
			float edge=1.-abs(dot(n,eye));
			reflection=vec3(.82,.92,1.)*edge*edge*.18;
			reflection+=vec3(1.,.94,.88)*(.54*pow(spec,68.)+.13*pow(spec,13.));
		}else{
			// Leave room for individual grains on the pale, glossy lip.
			result*=.95;
			reflection=vec3(1.,.89,.94)*.095*pow(spec,15.);
		}
		reflection+=sugar*vec3(.61,.70,.79);
	}
	result+=reflection*(.35+.65*lit);
}
