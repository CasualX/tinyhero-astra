// The mesh supplies the rolled edge and the pinch in the vinyl. Follow
// its local coordinates so the thread turns with each rounded corner.
vec3 cushionTop(vec3 pad){
	vec2 p=surface.zw-.5;
	vec2 q=abs(p)-.276;
	float radius=length(max(q,0.))+min(max(q.x,q.y),0.)+.276;
	float aa=clamp(.55*fwidth(radius),.006,.035);
	float groove=1.-smoothstep(.006,.016+aa,abs(radius-.376));
	float welt=1.-smoothstep(.005,.012+aa,abs(radius-.412));
	float thread=1.-smoothstep(.003,.009+aa,abs(radius-.327));
	float dash=smoothstep(-.55,.10,cos(81.68*(p.x+p.y)));
	vec3 c=pad*(1.-.52*groove-.44*smoothstep(.43,.50,radius));
	c=mix(c,vec3(1.,.88,.59),.29*welt+.49*thread*dash);
	// A pressed circus star on the red and blue blocks. The mark is
	// the same color as the pad so it cannot be mistaken for a pickup.
	if(color.x<.5 && (color.z<2.5 || abs(color.z-4.)<.5)){
		float angle=abs(mod(atan(p.x,-p.y+.00001)+.62832,1.25664)-.62832);
		float edge=length(p)*cos(angle-1.10)-.101;
		float stamp=1.-smoothstep(-aa,aa,edge);
		c*=1.-.15*stamp-.24*(1.-smoothstep(.002,.012+aa,abs(edge)));
		c+=vec3(.17,.13,.10)*(1.-smoothstep(.005,.015+aa,abs(edge-.018)));
	}
	vec3 halfDir=normalize(normalize(u_eye-pos)+vec3(-.48,-.44,.78));
	float glint=pow(max(0.,dot(normalize(normal),halfDir)),26.);
	c+=vec3(.29,.25,.21)*glint;
	return mix(c,modelPaint(c,pos.xy,7),.68);
}

// The old checkerboard was a mixture of flat and prelit drawings.
// Resolve the joint and rolled edge in world space across all of them.
vec3 circusFloor(int id){
	vec2 tile=pos.xy*2.;
	vec2 p=fract(tile)-.5;
	vec2 d=.5-abs(p);
	// Roll both edges together at a corner, leaving a small pocket
	// of dark grout where four tiles meet.
	float edge=max(.095,min(d.x,d.y))-length(max(.095-d,0.));
	float aa=clamp(.45*max(fwidth(tile.x),fwidth(tile.y)),.005,.09);
	float square=mod(floor(tile.x)+floor(tile.y),2.);
	// The raised gallery divider keeps its checkerboard. Covered
	// booths and teleporter surrounds use the same pink glaze.
	if(id==323 || (id==767 && terrainMask<.5)) square=1.;
	if(id==344) square=0.;
	vec3 c=mix(vec3(.16,.76,.76),vec3(.97,.16,.34),square);
	float glaze=hash(floor(tile));
	c*=.935+.075*glaze+.07*(noise(tile*5.)-.5);
	vec2 bevel=sign(p)*(1.-smoothstep(vec2(.022),vec2(.11),d));
	vec3 n=normalize(vec3(.48*bevel+.074*p,1.));
	c*=.98+dot(n.xy,vec2(-.43,-.58));
	vec3 view=normalize(u_eye-pos);
	vec3 r=reflect(-view,n);
	float polish=pow(max(0.,dot(r,normalize(vec3(-.36,-.62,.84)))),15.);
	c+=vec3(.115,.12,.15)*polish*(.57+.43*glaze);
	float lip=1.-smoothstep(.0,.018+aa,abs(edge-.05));
	c+=vec3(.24,.21,.18)*lip*clamp(-bevel.x-bevel.y,0.,1.);
	return mix(vec3(.145,.055,.17),c,smoothstep(.013-aa,.021+aa,edge));
}

// Follow the bend in each plank with the grain and painted stripes.
vec3 stageWood(float x,float y,float bay,int palette,float bend){
	float wobble=.051*(1.-color.z)*sin(6.283*bend+.45)*sin(3.14159*bend);
	float u=x+wobble;
	float s=fract(u*2.);
	float seam=min(s,1.-s);
	float b=bay+wobble;
	vec3 wood=vec3(1.23,.83,.43);
	if(palette==1){
		if(b>.81 && b<1.5) wood=vec3(.11,.47,1.08);
		if(b>2. && b<2.5) wood=vec3(1.13,.14,.67);
	}else if(palette==2){
		if(b>.5 && b<1.) wood=vec3(.20,.87,.31);
		if(b>1.5 && b<2.) wood=vec3(1.26,.70,.05);
	}else if(palette==3){
		float stain=smoothstep(.04,.66,b)*(1.-smoothstep(2.40,2.95,b));
		wood=mix(wood,vec3(.69,.245,.09),stain);
	}else if(palette==4){
		wood=mix(wood,vec3(.69,.30,.103),smoothstep(.0,.63,b));
		if(b>.50 && b<1.) wood=vec3(.39,.29,.55);
		if(b>1. && b<1.5) wood=vec3(1.,.51,.35);
		if(b>1.5 && b<2.) wood=vec3(.38,.51,.12);
		wood=mix(wood,vec3(1.23,.83,.43),smoothstep(2.,2.34,b));
	}
	float grain=hash(vec2(floor(u*2.),1.));
	wood*=.87+.16*grain;
	vec3 c=mix(wood,modelPaint(wood,vec2(u+.23,y),8),.75);
	c*=.62+.42*smoothstep(.01,.27,seam);
	c+=vec3(.21,.17,.13)*(1.-smoothstep(.02,.24,abs(s-.32)));
	// A few pin knots break up the long highlights on the maple.
	float knot=hash(vec2(floor(u*2.),3.));
	vec2 local=vec2(s-.49,1.3*(fract(y*.5)-.28-.37*knot));
	c*=1.-.49*step(.74,knot)*(1.-smoothstep(.015,.14,length(local)));
	c*=.56+.44*smoothstep(.00,.065,seam);
	return c;
}

vec3 guardRail(float u,float v){
	if(v>.815) return mix(vec3(1.33,.63,.045),vec3(.91,.34,.02),smoothstep(.90,1.,v));
	float seam=abs(fract(u*1.6+.5)-.5);
	vec3 c=vec3(1.06,.667,.311);
	c=mix(c,modelPaint(c,vec2(v,u),8),.56);
	c*=.56+.44*smoothstep(.0,.061,seam);
	c*=.55+.45*smoothstep(.10,.36,min(v,1.-v));
	c+=vec3(.245,.18,.13)*(1.-smoothstep(.0,.085,abs(v-.48)));
	return c;
}

// Splinters run with the boards. The courses behind them stay level
// even as the bottom of the wooden panel bows over the vinyl.
vec3 exposedBrick(vec3 wood, float x, float v){
	float y=(v-.505)*1.62+.043*cos(2.0944*x);
	vec2 p=vec2(x,y);
	vec2 grain=vec2(pos.x,y);
	float bite=.31*(1.-smoothstep(.06,.17,abs(y-.03)));
	float side=1.09-abs(x)-bite+.18*(noise(grain*vec2(4.,17.))-.5);
	float cut=.405-abs(y)-.085*pow(abs(x),4.);
	cut+=.11*(noise(grain*vec2(22.,3.))-.5)+.055*(noise(grain*vec2(48.,6.))-.5);
	float edge=min(side,cut);
	wood*=.56+.44*smoothstep(-.13,-.02,edge);
	wood+=vec3(.55,.32,.11)*(1.-smoothstep(.0,.043,abs(edge+.041)));
	if(edge<-.025) return wood;

	vec2 course=p*vec2(1.23,3.97)+.5;
	course.x+=.5*mod(floor(course.y),2.);
	vec2 joint=(.5-abs(fract(course)-.5))*vec2(1.,.4);
	float bevel=min(joint.x,joint.y);
	vec3 brick=mix(vec3(.77,.068,.035),vec3(1.13,.14,.057),hash(floor(course)));
	brick*=.82+.29*noise(p*26.);
	brick+=vec3(.25,.095,.055)*(1.-smoothstep(.025,.065,joint.y));
	vec3 c=mix(vec3(.69,.66,.59),brick,smoothstep(.011,.033,bevel));
	c*=.32+.68*smoothstep(.02,.15,edge);
	return mix(wood,c,smoothstep(-.022,.013,edge));
}

// The right side of the orange shell is punched through. A smaller
// shard lifts on the left, with a fracture running up from the split.
vec3 smashedInsert(vec3 orange,float x,float y){
	vec2 p=vec2(x,y);
	float chips=noise(p*vec2(16.,10.))-.5;
	float hole=length((p-vec2(.31,.065))*vec2(.67,1.))-.225+.14*chips;
	float split=abs(y-.185+.043*chips)-.045+.052*abs(x+.22);
	split=max(split,max(-.77-x,x-.42));
	float shard=abs(x+.48+.3*y)-.42*(y+.05);
	float crack=abs(x+.21-.53*abs(y)+.07*chips)-.032;
	float damage=min(hole,min(split,max(min(shard,crack),max(y-.20,-y-.32))));
	orange*=.48+.52*smoothstep(.0,.11,damage);
	orange+=vec3(.52,.25,.05)*(1.-smoothstep(.0,.037,abs(damage-.044)));
	return mix(vec3(.026,.005,.021),orange,smoothstep(-.017,.018,damage));
}

// Grain splits lengthwise where the nail broke through the shoulder.
vec3 splinteredWood(vec3 wood,float x,float v){
	vec2 p=vec2(x,(v-.755)*1.45);
	float fiber=noise(p*vec2(36.,5.))-.5;
	float cut=length(p)-.208+.14*fiber;
	float split=abs(abs(x)-.10+.15*p.y+.035*fiber)+.12*abs(p.y)-.063;
	cut=min(cut,split);
	wood*=.55+.45*smoothstep(-.05,.14,cut);
	wood+=vec3(.59,.34,.11)*(1.-smoothstep(.0,.046,abs(cut-.038)));
	return mix(vec3(.135,.045,.025),wood,smoothstep(-.02,.016,cut));
}

vec3 stageWall(){
	float bay=color.x;
	int palette=int(color.y+.5);
	float v=surface.z;
	float u=surface.w;
	if(v<0.)return guardRail(u,-v);
	if(v<1.){
		vec3 c=stageWood(u,2.*v,bay,palette,v);
		c*=.64+.47*smoothstep(.02,.19,min(v,1.-v));
		c+=vec3(.29,.215,.165)*(1.-smoothstep(.02,.17,abs(v-.57)));
		if(palette==7 || palette==8) c=exposedBrick(c,bay-1.5,v);
		if(palette==10 && bay>=-.5) c=splinteredWood(c,bay,v);
		return c;
	}
	// The panel sags at the middle. Compensate for part of the dip
	// to keep the center of the inset close to horizontal.
	float x=mod(bay,3.)-1.5;
	float h=v-1.;
	float y=(h-.53)*1.70+.08*cos(2.0944*x);
	float d=length(vec2(max(0.,abs(x)-.77),y));
	if(palette==6) d=length(vec2(x*.49,(h-.51)*1.27));
	vec3 rose=mix(vec3(1.16,.045,.36),vec3(.69,.012,.27),smoothstep(.14,.94,h));
	vec3 inset=vec3(.016,.68,.76);
	if(palette==2){
		inset=mix(vec3(.23,.41,.69),vec3(.70,.025,.59),1.-smoothstep(.04,1.04,abs(x)));
		rose=mix(rose,vec3(.84,.9,.09),.87*(1.-smoothstep(.09,1.22,abs(x))));
	}else if(palette==3){
		inset=mix(vec3(.68,.05,.41),vec3(.01,.83,.44),smoothstep(-.19,.62,x));
		inset=mix(inset,vec3(.82,.93,.045),1.-smoothstep(.05,.52,length(vec2(x+.76,y))));
		rose=mix(rose,vec3(.28,.32,.88),1.-smoothstep(.0,.66,abs(x+.94)));
	}else if(palette==4){
		inset=mix(inset,vec3(.21,.94,.06),1.-smoothstep(.05,.62,length(vec2(abs(x+.35)-.66,y+.13))));
		rose=mix(rose,vec3(1.,.78,.09),1.-smoothstep(.03,.47,abs(abs(x)-1.05)));
	}else if(palette==5 || palette==8 || palette==9){
		// Upper booths have individual pink surrounds over a teal skirt.
		// The round end buttons meet the long inserts at the same depth.
		float side=palette==9 ? abs(x)*.56 : max(0.,abs(x)-.66);
		y=palette==9 ? (h-.51)*1.26 : y*.75;
		d=length(vec2(side,y));
		float join=.84-side;
		float gap=smoothstep(.56,.68,d)*smoothstep(.075,.20,h-1.6*join*join);
		// The pink edging wraps around the outer corners.
		gap*=1.-smoothstep(.41,.70,color.z-.40*y*y);
		vec3 teal=mix(vec3(.008,.53,.62),vec3(.003,.12,.19),smoothstep(.42,.98,h));
		rose=mix(rose*1.22,teal,gap);
		inset=mix(vec3(1.38,.75,.055),vec3(.74,.24,.018),smoothstep(-.10,.33,y));
		if(palette==8) inset=smashedInsert(inset,x,y);
	}else if(palette==10){
		// The nail pushes the turquoise button and its welt outward.
		vec2 socket=vec2(bay*1.35,(h-.47)*1.40);
		d=length(socket);
		float tear=d+.095*(noise(socket*13.)-.5);
		inset=mix(vec3(.055,.014,.064),inset,smoothstep(.22,.31,tear));
	}
	rose*=.86+.25*smoothstep(.01,.20,h);
	rose+=vec3(.34,.115,.10)*(1.-smoothstep(.01,.115,abs(d-.59)))*(1.-smoothstep(-.4,.4,y));
	vec3 c=mix(rose,vec3(.28,.019,.24),1.-smoothstep(.45,.54,d));
	c=mix(c,inset*(.60+.43*(1.-smoothstep(.035,.46,d))),1.-smoothstep(.37,.445,d));
	c*=.55+.45*smoothstep(.0,.18,1.-h);
	return mix(c,modelPaint(c,vec2(u,h),7),.58);
}

// Freestanding bumpers have a stitched cap and a continuous vinyl side.
vec3 circusWall(bool crown){
	if(color.z<1.5) return stageWall();
	vec3 gold=vec3(1.,.67,.22);
	vec3 rose=vec3(.95,.075,.29);
	vec3 blue=vec3(.10,.36,.91);
	vec3 mint=vec3(.10,.79,.64);
	vec3 pad=color.z<2.5?rose:color.z<3.5?gold:color.z<4.5?blue:mint;
	if(crown) return cushionTop(pad);
	float along=color.y>.5?pos.y:pos.x;
	float foot=surface.w-surface.z;
	vec3 vinyl=mix(pad,modelPaint(pad,vec2(along,surface.z),7),.52);
	return vinyl*(.62+.38*smoothstep(0.,.42,foot));
}

// The deep green pool covers the damaging cells. A thin wet fringe and
// separate beads spill out onto the carpet. Both fields share their
// edge samples, even where the puddle crosses a chunk boundary.
vec3 slime(vec2 p,vec2 uv,int mask,vec3 carpet){
	float pool=coverage(mask&511,uv);
	float spill=coverage(mask>>9,uv);
	float bed=noise(p*1.83);
	float grain=noise(p*5.7);
	float h=pool+.32*spill-.48+.155*(bed-.5)+.063*(grain-.5);

	// Satellite drops have a fixed footprint, with room between them.
	vec2 q=p*1.39+vec2(.34,-.24)*bed;
	vec2 cell=floor(q);
	vec2 local=fract(q)-.5+.36*(vec2(hash(cell),hash(cell+6.))-.5);
	float size=-.11+.36*hash(cell+2.6);
	float bead=size*smoothstep(.15,.64,spill)-length(local);
	h=max(h,bead-.18*(1.-smoothstep(.17,.57,spill)));
	if((mask & (1<<18))!=0){
		vec2 v=uv-.5;
		float splash=min(length(v+vec2(.1,.13))-.215,length(v-vec2(.16,.18))-.115);
		h=max(h,-splash+.095*(grain-.5));
	}

	vec2 slope=vec2(dFdx(h),-dFdy(h));
	float sun=dot(slope,vec2(.72,.69))/max(.001,length(slope));
	float lip=1.-smoothstep(.013,.113,abs(h-.043));
	carpet*=.69+.31*smoothstep(.01,.13,-h);
	if(h<-.035) return carpet;

	// Slow folds move below a clear, glossy skin. Keep the silhouettes
	// anchored to the map while the specular streaks roll over them.
	float t=u_time*.26;
	float drift=noise(.91*p+vec2(.54,-.74)*t);
	vec2 flow=p*vec2(1.43,1.81)+vec2(1.71,1.34)*drift+vec2(-.76,.49)*t;
	float fold=noise(flow);
	float sheen=.57*fold+.28*drift+.15*grain;
	vec3 gel=mix(vec3(.014,.29,.135),vec3(.39,.92,.034),smoothstep(.23,.82,sheen));
	gel+=vec3(.13,.21,.03)*smoothstep(.69,.86,sheen);
	float ribbon=1.-smoothstep(.0,.055,abs(sheen-.61));
	gel+=vec3(.17,.23,.09)*ribbon*smoothstep(.32,.68,bed);
	gel+=vec3(.075,.12,.02)*smoothstep(.69,.91,noise(p*10.4+drift));
	gel=bubbles(gel,p*1.18,u_time*.49,vec3(.05,.46,.12),vec3(.31,.43,.01),vec3(.62,.85,.29));

	// A soft wake spreads behind the player's boots and fades at rest.
	vec2 stepDir=u_velocity/max(1.,length(u_velocity));
	float speed=smoothstep(.35,6.,length(u_velocity));
	float age=fract(u_time*2.35);
	float r=length(p-u_player.xy+stepDir*(.15+.66*age));
	float ring=abs(r-.23-.51*age+.066*(grain-.5));
	gel+=vec3(.32,.43,.19)*(1.-smoothstep(.0,.066,ring))*sin(3.14159*age)*speed;

	vec3 rim=mix(vec3(.015,.38,.092),vec3(.44,.86,.065),smoothstep(-.76,.74,sun));
	vec3 c=mix(rim,gel,smoothstep(.03,.205,h));
	c+=vec3(.40,.47,.29)*lip*smoothstep(.37,.99,sun);
	c+=vec3(.38,.34,.28)*smoothstep(.64,.99,sun)*(1.-smoothstep(.0,.032,abs(h-.063)));
	c*=.47+.53*smoothstep(-.003,.045,h);
	return mix(carpet,c,smoothstep(-.018,.016,h));
}
