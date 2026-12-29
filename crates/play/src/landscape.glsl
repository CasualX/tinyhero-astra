#version unified 330 core, 300 es
#ifdef GLSL_ES
precision highp float;
precision highp int;
precision highp sampler2D;
#endif
VARYING vec3 pos;
VARYING vec3 normal;
VARYING vec4 surface;
VARYING float terrainMask;
VARYING vec3 color;
uniform mat4 u_transform;
uniform vec3 u_eye;
uniform float u_distance;
uniform vec3 u_player;
uniform vec2 u_velocity;
uniform float u_time;
uniform int u_world;
uniform sampler2D u_tiles;

#ifdef VERTEX_SHADER
// The depth prepass must rasterize exactly the same fragments.
invariant gl_Position;
in vec3 a_pos;
in vec3 a_color;
in vec3 a_normal;
in vec4 a_surface;

// Animation records are packed below the tiles by convert_tiles.py.
// Resolve once per vertex so each chunk can stay in a static buffer.
int currentImage(int image){
	int row=1920+u_world*2;
	ivec4 record=ivec4(texelFetch(u_tiles,ivec2(image,row),0)*255.+.5);
	if(record.y==0) return image;
	int frame=int(u_time*32.)/record.x % record.y;
	int index=record.z+256*record.w+frame;
	ivec2 ref=ivec2(texelFetch(u_tiles,ivec2(index,row+1),0).rg*255.+.5);
	return ref.x+256*ref.y;
}
void main(){
	pos=a_pos;
	normal=a_normal;
	color=a_color;
	surface=a_surface;
	terrainMask=a_color.z;
	if(a_surface.x==20.) color+=float(u_world*768);
	if((a_surface.x>0. && a_surface.x<9.) || a_surface.x==19.){
		int id=currentImage(int(a_color.x))+u_world*768;
		color=vec3(float(id%64),float(id/64),a_color.y);
	}
	gl_Position=u_transform*vec4(a_pos,1.);
}
#endif

#ifdef FRAGMENT_SHADER
#include "pixelart.glsl"
#include "lighting.glsl"
uniform float u_softness;
uniform vec3 u_lamp;
uniform vec4 u_mist;
uniform sampler2D u_atlas;
uniform vec3 u_flash;
uniform float u_glow_strength;
out vec4 frag;
#include "grain.glsl"
float sunlight(vec3 p){
	vec3 coord=shadowCoords(p);
	vec2 uv=coord.xy;
	if(any(greaterThan(abs(uv-.5),vec2(.499)))) return 1.;
	float size=float(textureSize(u_shadow,0).x);
	float lit=0.;
	if(u_softness>1.5){
		// Blend the outermost taps by texel coverage. Widely spaced
		// nearest samples otherwise leave steps under the long cake walls.
		vec2 pixel=uv*size-.5;
		ivec2 origin=ivec2(floor(pixel));
		float weight=0.;
		for(int x=-1;x<=2;x++) for(int y=-1;y<=2;y++){
			ivec2 offset=ivec2(x,y);
			vec2 w=clamp(u_softness-abs(vec2(offset)-fract(pixel)),0.,1.);
			float z=texelFetch(u_shadow,origin+offset,0).r;
			lit+=w.x*w.y*step(coord.z-.0027,z);
			weight+=w.x*w.y;
		}
		return lit/weight;
	}
	float stepSize=u_softness/size;
	for (int x=-1;x<=1;x++) for (int y=-1;y<=1;y++){
		float z=texture(u_shadow,uv+vec2(float(x),float(y))*stepSize).r;
		lit+=step(coord.z-.0027,z);
	}
	return lit/9.;
}
// A corner shared with the next tile contributes the same distance
// along their common edge, even where the bank turns away.
float bankDistance(){
	int sides=int(terrainMask+.5);
	vec2 uv=surface.zw;
	float d=min((sides&1)!=0?uv.y:1., (sides&2)!=0?1.-uv.x:1.);
	d=min(d,min((sides&4)!=0?1.-uv.y:1., (sides&8)!=0?uv.x:1.));
	if((sides&16)!=0) d=min(d,length(uv));
	if((sides&32)!=0) d=min(d,length(uv-vec2(1,0)));
	if((sides&64)!=0) d=min(d,length(uv-1.));
	if((sides&128)!=0) d=min(d,length(uv-vec2(0,1)));
	return d;
}
uniform sampler2D u_reflection;
uniform vec2 u_viewport;

// Four soft taps of the half-size, premultiplied mirror buffer.
vec4 reflection(vec2 ripple){
	vec2 pixel=1./vec2(textureSize(u_reflection,0));
	vec2 uv=gl_FragCoord.xy/u_viewport;
	uv+=pixel*ripple*.84;
	vec2 tap=pixel*vec2(.42,.66);
	return .25*(texture(u_reflection,uv+tap)+texture(u_reflection,uv-tap)
		+texture(u_reflection,uv+vec2(tap.x,-tap.y))+texture(u_reflection,uv-vec2(tap.x,-tap.y)));
}

#include "ice.glsl"
vec3 water(vec2 p,vec3 base){
	float t=u_time;
	float bend=noise(p*1.35+vec2(.17*t,-.26*t));
	vec2 q=p*vec2(1.7,4.7)+vec2(.21,.56)*bend;
	float crest=noise(q+vec2(t*.48,t*.13));
	float trough=noise(q*1.37-vec2(t*.52,t*.42));
	float waves=crest-trough;
	float sparkle=noise(p*vec2(4.,17.)+vec2(t*.8,t*.3));
	vec3 c=base;
	if(u_world==0){
		float d=bankDistance();
		float edge=d+.09*(bend-.5)+.043*waves;
		float shallow=1.-smoothstep(.0,.93,edge);
		c=mix(vec3(.085,.405,.785),vec3(.16,.76,.92),shallow*.84+.26*bend);
		// Moving ribbons of light refracted onto the river bed.
		vec2 f=p*4.4+bend*3.1+waves*.42;
		float lens=abs(sin(f.x+.32*t)+sin(f.y-.56*t)+.64*cos(f.x+f.y+.4*t));
		c+=vec3(.035,.082,.08)*(1.-smoothstep(.0,.24,lens));
		float foam=1.-smoothstep(.037,.095,edge+.028*sparkle);
		foam+=.52*(1.-smoothstep(.009,.034,abs(edge-.16-.06*crest)))*smoothstep(.23,.64,sparkle);
		c=mix(c,vec3(.78,1.,1.),foam);
	}else if(u_world==2){
		// Deep moat. A broken reflected line runs along the foot of the
		// masonry, in the dark band beneath the projecting capstones.
		float edge=bankDistance()+.086*waves+.024*(bend-.5);
		float open=smoothstep(.04,.94,edge);
		c=mix(vec3(.055,.058,.21),vec3(.085,.245,.54),open);
		c+=vec3(.035,.12,.17)*bend;
		// Broken ribbons of rose and lilac reflected in the dark moat.
		float sky=noise(p*vec2(.34,.18)+.21*waves+.08*bend);
		c+=vec3(.50,.085,.19)*smoothstep(.4,.96,sky)*open;
		float glint=smoothstep(.64,.94,sparkle+.32*waves);
		c+=mix(vec3(.22,.47,.54),vec3(.85,.45,.34),sky)*glint*glint*open;
		float ripple=1.-smoothstep(.012,.055,abs(edge-.21-.085*crest));
		c+=vec3(.16,.33,.41)*ripple*smoothstep(.29,.72,noise(p*2.7+vec2(.48,-.47)*t));
		c+=vec3(.15,.43,.48)*smoothstep(.45,.76,waves+.12*sparkle)*open;
		return c*(.84+.24*bend+.18*waves);
	}
	c*=.89+.19*bend+.14*waves;
	c+=vec3(.27,.44,.49)*smoothstep(.43,.69,waves+sparkle*.10);
	c+=vec3(.65,.76,.79)*smoothstep(.87,1.05,sparkle+.23*waves);
	return c;
}

// A blister rises, catches a crescent of sky, then breaks into a ring.
// Jitter both timing and position so adjacent bubbles never pulse in sync.
vec3 bubbles(vec3 c,vec2 p,float t,vec3 base,vec3 highlight,vec3 shine){
	vec2 cell=floor(p*.76);
	float k=hash(cell);
	float age=fract(t*(.65+.6*k)+hash(cell+7.13));
	vec2 v=fract(p*.76)-.5+.32*(vec2(k,hash(cell-2.27))-.5);
	v.y*=1.13;
	float radius=(.052+.157*hash(cell+2.6))*smoothstep(.12,.58,age);
	float pop=smoothstep(.63,.91,age);
	float dist=length(v);
	float rim=dist-radius-.14*pop;
	float fade=smoothstep(.09,.37,age)*(1.-smoothstep(.60,.94,age));
	float dome=(1.-smoothstep(-.012,.012,rim))*(1.-smoothstep(.61,.67,age));
	vec2 n=v/max(.01,radius);
	vec3 oil=base+highlight*smoothstep(-.3,.83,-n.y);
	oil+=vec3(.67,.54,.41)*(1.-smoothstep(.08,.27,length(n+vec2(.36,.44))));
	c=mix(c,oil,dome);
	c+=fade*(1.-smoothstep(.0,.023,abs(rim)))*mix(vec3(.14,.08,.105),shine,smoothstep(-.02,.09,v.y));
	return c;
}

vec3 pitch(vec2 p){
	float t=u_time*.31;
	float swell=noise(p*.92+vec2(t*.3,-t*.54));
	float fold=noise(p*vec2(1.3,1.9)+vec2(swell*1.6-t*.51,swell*.73+t*.21));
	float glint=noise(p*vec2(2.4,6.)+fold*2.+t*.4);
	float light=fold*.71+swell*.24+glint*.14;
	vec3 c=mix(vec3(.022,.014,.039),vec3(.152,.091,.143),smoothstep(.24,.76,light));
	c+=vec3(.24,.13,.115)*smoothstep(.69,.86,light);
	c+=vec3(.21,.14,.12)*(1.-smoothstep(.0,.024,abs(light-.70)))*smoothstep(.4,.8,glint);
	float d=bankDistance()+.04*fold;
	c*=.58+.42*smoothstep(.03,.24,d);
	c+=vec3(.38,.18,.076)*(1.-smoothstep(.0,.04,abs(d-.068)))*(.34+.66*glint);
	return bubbles(c,p,t,vec3(.048,.022,.049),vec3(.13,.092,.144),vec3(.76,.42,.116));
}

// A curl of cream with a brighter leading edge. Turn each wisp around
// its own center so it can follow a bend without stretching the UVs.
float creamTrail(vec2 uv,vec2 dir){
	// Skew the pattern away from the straight runs of the river.
	const mat2 turn=mat2(.8,.6,-.6,.8);
	uv=turn*uv;
	dir=turn*dir;
	vec2 cell=floor(uv);
	float seed=hash(cell);
	vec2 v=fract(uv)-.5+.32*(vec2(hash(cell-3.),hash(cell+5.))-.5);
	float along=dot(v,dir)*mix(1.05,2.4,seed);
	float across=dot(v,vec2(-dir.y,dir.x))+(seed-.5)*along*along;
	float taper=smoothstep(-.36,-.03,along)*(1.-smoothstep(.09,.21,along));
	float span=abs(across)/(.009+.019*taper);
	float line=1.-smoothstep(.0,1.3,span);
	float tip=1.-smoothstep(.0,.034,length(vec2(along-.193,across)));
	return (.18+.82*hash(cell+1.7))*(taper*line+tip);
}

// The mesh carries the same current vectors that move swimmers. Sample
// two scrolling layers, resetting each only while the other is opaque.
vec3 chocolateWaves(vec2 p,vec2 flow,float phase,vec2 offset){
	float speed=length(flow);
	vec2 q=p-1.65*flow*(phase-.5);
	float curl=noise(q*1.14+vec2(.15,-.21)*u_time);
	vec2 swirl=vec2(1.31,1.56)*curl;
	float wave=noise(q*vec2(1.7,3.8)+swirl);
	float streak=0.;
	if(speed>0.){
		wave=mix(wave,noise(q*vec2(3.8,1.7)+swirl),abs(flow.y));
		vec2 uv=p-2.*flow*(phase-.5)+.16*curl+.042*wave;
		streak=smoothstep(.1,.98,speed)*creamTrail(uv*.72+offset,flow/speed);
	}
	// Crossfade the highlights themselves so they don't flash when
	// two wave heights blend through the specular threshold.
	wave+=.40*curl;
	float glint=1.-smoothstep(.0,.056,abs(wave-1.047));
	return vec3(wave,streak,glint);
}

vec3 chocolate(vec2 p){
	float t=u_time;
	vec2 flow=color.xy/7.5;
	vec3 layers;
	if(dot(flow,flow)>0.){
		float phase=fract(t*.76+.36*noise(p*.34));
		vec3 a=chocolateWaves(p,flow,phase,vec2(0.));
		vec3 b=chocolateWaves(p,flow,fract(phase+.5),vec2(4.37,7.61));
		layers=mix(a,b,smoothstep(0.,1.,abs(2.*phase-1.)));
	}else{
		layers=chocolateWaves(p,flow,.5,vec2(0.));
	}
	float wave=layers.x;
	float cream=noise(p*.87+vec2(.04,-.11)*t+wave*.37);
	float fleck=noise(p*vec2(5.,12.)+wave+t*.15);
	float hot=smoothstep(.22,.82,surface.y);
	vec3 cocoa=mix(vec3(.48,.247,.145),vec3(.385,.141,.047),hot);
	vec3 c=cocoa*(.70+.39*wave+.34*cream);
	// Soft folds of milk and broken streaks of reflected sky.
	float fold=smoothstep(.86,1.23,wave);
	c+=vec3(.22,.139,.085)*fold;
	c+=vec3(.56,.46,.32)*layers.z*smoothstep(.30,.79,fleck);
	c+=vec3(.53,.37,.22)*smoothstep(1.17,1.31,wave+.07*fleck);
	float d=bankDistance();
	c+=vec3(.34,.235,.145)*layers.y*smoothstep(.10,.52,d);
	float edge=d+.088*(wave-.65)+.05*(fleck-.5);
	c*=.62+.38*smoothstep(.0,.25,d);
	float foam=1.-smoothstep(.024,.088,edge);
	foam+=.52*(1.-smoothstep(.0,.031,abs(edge-.152)))*smoothstep(.44,.8,cream);
	c=mix(c,vec3(1.,.736,.421),foam*(.46+.47*fleck));
	if(hot>0.){
		vec3 boil=bubbles(c,p*1.20,.435*t,vec3(.59,.211,.058),vec3(.42,.293,.074),vec3(1.,.746,.393));
		c=mix(c,boil,hot*smoothstep(.04,.23,d));
	}
	return c;
}

// Quadratic B-spline weights for the neighboring cell centers. At
// either edge the two shared samples have exactly equal weights.
vec3 weights(float t){
	float a=1.-t;
	return vec3(.5*a*a,.5+a*t,.5*t*t);
}
float coverage(int bits,vec2 uv){
	vec3 x=weights(uv.x);
	vec3 y=weights(uv.y);
	ivec3 columns=ivec3(bits) >> ivec3(0,1,2);
	vec3 rows=vec3(dot(x,vec3(columns & 1)),
	               dot(x,vec3((columns >> 3) & 1)),
	               dot(x,vec3((columns >> 6) & 1)));
	return dot(y,rows);
}

// A soft, raised caramel rim catches the light on the upper left.
// A little spilled caramel beads up outside the puddle.
vec3 caramel(vec2 p,float amount,float bed,float clump,vec3 grass){
	float pool=amount-.455+.41*(bed-.5)+.12*(clump-.5);
	vec2 q=p*1.78+vec2(.31,-.27)*bed;
	vec2 cell=floor(q);
	float seed=hash(cell);
	vec2 xy=fract(q)-.5+.35*(vec2(hash(cell+7.),hash(cell-2.))-.5);
	float radius=(.04+.23*seed)*smoothstep(.035,.18,amount)*smoothstep(.43,.64,seed);
	float h=max(pool,radius-length(xy)-.18*(1.-smoothstep(.02,.07,radius)));
	vec2 slope=vec2(dFdx(h),-dFdy(h));
	float sun=dot(slope,vec2(.8,.6))/max(.001,length(slope));
	float lip=1.-smoothstep(.0,.13,abs(h-.025));
	// Thick caramel folds in place. Keep the outline fixed where
	// friction starts, even as the gloss travels over the surface.
	vec3 glaze=vec3(.69,.343,.049);
	if(h>0.){
		float t=u_time*.16;
		float swirl=noise(p*.89+vec2(t,-.6*t));
		vec2 uv=p*vec2(1.18,1.64)+swirl*vec2(1.5,1.92);
		float melt=noise(uv+vec2(-.73,.42)*t);
		float fold=.59*melt+.25*swirl+.16*bed;
		float ribbon=1.-smoothstep(.0,.052,abs(fold-.626));
		vec3 syrup=mix(vec3(.552,.22,.038),vec3(.84,.462,.076),smoothstep(.18,.84,fold));
		syrup+=vec3(.23,.135,.041)*ribbon*smoothstep(.23,.75,clump);
		syrup+=vec3(.24,.171,.067)*smoothstep(.73,.84,fold);
		glaze=mix(glaze,syrup,smoothstep(0.,.26,h));
	}
	glaze*=1.-.52*lip;
	glaze+=vec3(.93,.68,.39)*lip*smoothstep(-.25,.84,sun);
	glaze+=vec3(.54,.42,.23)*smoothstep(.68,.97,sun)*smoothstep(.83,.97,lip);
	grass*=.73+.27*smoothstep(.03,.14,abs(h));
	return mix(grass,glaze,smoothstep(-.027,.018,h));
}

// Match the grass in the original cobbles to the continuous garden floor.
const vec3 mintGrass=vec3(.18,.56,.342);
vec3 gardenGrass(float bed){
	return mix(vec3(.085,.35,.29),vec3(.09,.48,.276),bed);
}

vec3 blendedGround(vec2 p,vec2 uv,vec3 field){
	int paintMask=int(field.x+.5);
	int landMask=int(field.y+.5);
	float amount=0.;
	if(paintMask==landMask) amount=1.;
	else if(paintMask!=0) amount=coverage(paintMask,uv)/coverage(landMask,uv);

	// Respect shared grass corners even when two puddles abut.
	if(u_world!=0 && field.z>.5){
		ivec4 bits=ivec4(int(field.z+.5)) >> ivec4(0,1,3,2);
		vec4 cut=vec4(bits & 1);
		vec2 row=mix(cut.xz,cut.yw,uv.x);
		float grass=mix(row.x,row.y,uv.y);
		amount=min(amount,1.-grass);
	}

	// Both pigments share the same world-space grain.
	float bed=noise(p*1.35);
	float clump=noise(p*4.);
	float grit=noise(p*16.);
	float grain=hash(floor(p*48.))-.5;
	float light=.68+.34*bed+.17*clump+.09*grit+.09*grain;
	vec3 grass=mintGrass*light;
	if(u_world==1) return caramel(p,amount,bed,clump,grass);

	float relief=.33*(bed-.5)+.22*(clump-.5)+.21*(grit-.5);
	float dust=u_world==0 ? field.z : 0.;
	vec3 base=vec3(.475,.266,.081)*light;
	vec3 paint=vec3(.98,.58,.35)*light+vec3(.055,.041,.028);
	if(u_world==2){
		// Patches of turf poking through a worn, gravelly path.
		grass=gardenGrass(bed)*light;
		base=grass;
		paint=vec3(.80,.51,.245)*(light+.31*(grit-.5)+.17*grain);
		paint=mix(paint,grass,.48*smoothstep(.52,.81,grit+.13*grain));
		amount=smoothstep(.08,.84,amount);
	}else{
		// Loose dust settles in a soft skirt beneath the sandstone.
		float wash=smoothstep(.22,.80,dust+.68*relief);
		base=mix(base,paint,.73*wash);
	}
	if(amount>0. && amount<1.){
		// Break off small clusters of the opposite pigment along the edge.
		float contour=amount-.5+4.*amount*(1.-amount)*(relief+.04*grain);
		float fringe=1.-smoothstep(.0,.30,abs(contour));
		float edge=smoothstep(-.06,.06,contour);
		float scatter=noise(p*19.+7.4);
		float chips=smoothstep(.64,.80,scatter+.28*(grit-.5))*fringe;
		amount=mix(smoothstep(-.30,.30,contour),edge,.68);
		amount=mix(amount,1.-edge,chips*.93);
		base*=1.-.15*fringe;
		paint+=vec3(.085,.065,.028)*fringe;
	}
	return mix(base,paint,amount)*(1.-.37*smoothstep(.63,1.,dust));
}

// Small, still pools set into sticky soil. Leave dry gaps even along a
// straight bank so the continuous, bubbling surface reads as the drop.
vec3 tarSeep(vec2 p,vec2 uv,int landMask,vec3 soil){
	// Recover the cell before the bank mesh displaced its corners.
	vec2 cell=floor(p-uv+.5);
	float k=hash(cell);
	float j=hash(cell+7.13);
	// Run the pair along the shore. Free-standing spills can face either way.
	const int eastWest=8|32, northSouth=2|128;
	bool vertical=(landMask&eastWest)!=eastWest || ((landMask&northSouth)==northSouth && j<.5);
	vec2 q=(vertical ? uv.yx : uv)-.5;
	if(k<.5) q.x=-q.x;
	float scatter=hash(cell-2.27);
	vec2 a=q-vec2(-.205,.34*(j-.5));
	vec2 b=q-vec2(.245,.35*(scatter-.5));
	float d=min(length(a*vec2(.96,1.08))-(.147+.071*k),length(b)-(.09+.074*j));
	if(scatter>.65){
		vec2 drop=q-vec2(.04,-.31);
		d=min(d,length(drop)-.065);
	}
	d+=.088*(noise(p*6.)-.5)+.028*(noise(p*15.)-.5);
	// The lower rim catches the sun, with a sliver of sky opposite it.
	vec2 slope=vec2(dFdx(d),-dFdy(d));
	float sun=dot(slope,vec2(.6,.8))/max(.001,length(slope));
	float rim=1.-smoothstep(.012,.065,abs(d-.022));
	vec3 clay=mix(vec3(.23,.095,.044),vec3(.94,.58,.28),smoothstep(-.2,.92,sun));
	soil*=.7+.3*smoothstep(.03,.13,d);
	soil=mix(soil,clay,rim);
	vec3 oil=vec3(.052,.026,.057);
	oil+=vec3(.39,.29,.34)*smoothstep(.70,1.,-sun)*(1.-smoothstep(.0,.04,abs(d+.052)));
	return mix(soil,oil,1.-smoothstep(-.022,.008,d));
}

// The original palette approximated translucent shadows by alternating
// black pixels. Detect that pattern locally, restoring a continuous shade.
vec3 terrainColor(ivec2 cell,ivec2 pixel,vec3 c,vec2 p,bool floorFill){
	// Match palette entries against the original ink, never an interpolated color.
	vec3 ink=texelFetch(u_tiles,cell+pixel,0).rgb;
	vec3 sum=vec3(0.);
	int blacks=0;
	const ivec2 steps[4]=ivec2[4](ivec2(-1,0),ivec2(1,0),ivec2(0,1),ivec2(0,-1));
	for(int i=0;i<4;i++){
		vec3 sampleColor=texelFetch(u_tiles,cell+clamp(pixel+steps[i],ivec2(0),ivec2(31)),0).rgb;
		sum+=sampleColor;
		if(dot(sampleColor,sampleColor)<.0001) blacks++;
	}
	float shadow=1.;
	if(dot(ink,ink)<.0001 && blacks<=1){
		ink=sum/float(4-blacks);
		c=ink;
		shadow=.64;
	} else if(blacks>=3) {
		c=ink;
		shadow=.64;
	}
	// Match the floor ink wherever it occurs, including around trees,
	// pickups, rocks and other artwork painted on top of a ground tile.
	bool soil=u_world==0 && ink.b<.01 && ink.r<.61 && ink.r>.1 && ink.g<.42;
	bool grass=(u_world==1 || u_world==2) && ink.r<.01 && ink.b<.01 && ink.g>.1 && ink.g<.56;
	if(!soil && !grass && !floorFill) return c*shadow;
	float bed=noise(p*1.35);
	if(soil) c=mix(vec3(.48,.266,.093),c,.13);
	else if(grass) c=u_world==2 ? gardenGrass(bed) : mintGrass;
	else c=mix(c,sum*.25,.73);
	float tuft=noise(p*4.);
	float fleck=noise(p*16.);
	float grain=hash(floor(p*48.))-.5;
	c*=.68+.34*bed+.17*tuft+.09*fleck+.09*grain;
	if(u_world==0 && !soil) c+=vec3(.063,.044,.024);
	return c*shadow;
}
// World coordinates carry the icing across tile boundaries. The same
// pastry coordinates wrap both axes of a corner, including the filling.
vec3 cake(bool top){
	vec3 glaze=abs(color.y-820.)<.5 ? vec3(1.,.53,.81) : vec3(.34,.87,.96);
	float swirl=noise(pos.xy*3.1);
	float sugar=noise(pos.xy*19.);
	vec3 frosting=mix(glaze,vec3(1.,.98,.96),.07+.24*swirl+.13*sugar);
	if(top) return frosting;
	float d=surface.z;
	float along=pos.x+pos.y;
	vec2 p=vec2(along,d);
	float wave=noise(vec2(along*2.7,.3));
	float scallop=cos(9.42*along+2.6*wave);
	float lip=min(.325+.068*scallop+.17*pow(max(0.,scallop),4.)*wave,surface.w*.30);
	if(d<lip){
		float rim=1.-smoothstep(.0,.065,lip-d);
		float shine=1.-smoothstep(.0,.04,abs(d-.037));
		float piping=smoothstep(.72,.99,cos(18.85*along+1.6*wave));
		return frosting*(1.-.19*rim)+(.085+.08*piping)*shine;
	}
	float grain=noise(p*24.);
	float fleck=hash(floor(p*41.));
	float crumb=noise(p*8.);
	vec3 sponge=vec3(.46,.20,.125)*(.61+.47*crumb+.34*grain+.23*fleck);
	sponge*=1.-.32*smoothstep(.71,.91,grain);
	float z=d+.05*(wave-.5);
	float filling=abs(z-.99);
	sponge*=.65+.35*smoothstep(.09,.17,filling);
	vec3 cream=mix(vec3(.98,.77,.45),vec3(1.,.93,.75),smoothstep(.92,1.03,z));
	cream=mix(cream,glaze*.83,1.-smoothstep(.016,.038,abs(z-.97)));
	vec3 c=mix(sponge,cream,1.-smoothstep(.083,.103,filling));
	float foot=surface.w-d;
	c=mix(c,glaze,1.-smoothstep(.102,.133,foot+.02*scallop));
	return c*(.52+.48*smoothstep(.0,.14,d-lip))*(.71+.29*smoothstep(.0,.39,foot));
}

#include "castle.glsl"
// Short, brushed fibres in world space. Keep the nap continuous right
// across the white return spot and darken it just under the cushion nose.
vec3 baize(bool spot){
	vec2 p=pos.xy;
	float nap=noise(p*vec2(1.7,.74));
	float grain=noise(p*vec2(18.,12.)+nap);
	float fine=1.-smoothstep(.021,.048,length(fwidth(p)));
	float fibre=hash(floor(p*35.));
	vec3 felt=mix(vec3(.015,.42,.116),vec3(.048,.57,.19),.32+.36*nap);
	felt*=.925+.15*grain+.165*fine*(fibre-.5);
	felt*=.52+.48*smoothstep(-.16,.85,terrainMask);
	if(spot){
		float d=length(surface.zw-.5);
		float w=max(.006,.55*fwidth(d));
		vec3 ring=mix(vec3(.99,.97,.82),vec3(.018,.021,.057),smoothstep(.263-w,.263+w,d));
		felt=mix(ring,felt,smoothstep(.474-w,.474+w,d));
	}
	return felt;
}

#include "circus.glsl"
#include "playing_card.glsl"
#include "sand.glsl"
#include "canopy.glsl"
#include "stage_light.glsl"
#include "plaza_light.glsl"
#include "candy_light.glsl"
#include "carnival_light.glsl"
#include "gallery_light.glsl"
#include "gallery.glsl"

void main(){
	int material=int(max(0.,surface.x)+.5);
	vec3 delta=pos-u_player;
	vec3 c=color;
	float emission=material==0?surface.y:0.;

	if(material==0){
		c=mix(modelPaint(c,surface.zw,int(.5-surface.x)),c,clamp(emission,0.,1.));
	}else if(material==20){
		c=deckFace(surface.zw,int(surface.y+.5),color);
	}else if(material==8){
		c=ice(pos.xy);
	}else if(material==16){
		c=chocolate(pos.xy);
	}else if(material==17 || material==18){
		c=circusWall(material==17);
	}else if(material==14 || material==15){
		c=cake(material==14);
	}else if(material==12 || material==13){
		c=blendedGround(pos.xy,surface.zw,color);
		if(material==13) c=tarSeep(pos.xy,surface.zw,int(color.y+.5),c);
	}else if(material==11){
		c*=.68+.34*noise(pos.xy*8.)+.22*noise(pos.xy*25.)+.13*hash(floor(pos.xy*53.));
	}else if(material==10){
		// Wind-cut sandstone. World space keeps the grain unbroken at
		// every turn, on narrow bevels and across the top triangulation.
		vec2 p=pos.xy;
		float bed=noise(p*.81);
		float streak=noise(p*vec2(2.1,4.7)+pos.z*.65);
		float grit=noise(p*18.+pos.z*13.);
		float dust=.73+.25*bed+.13*streak+.10*grit;
		float h=pos.z*2.4+bed*.85+streak*.21;
		float seam=smoothstep(.83,.99,fract(h));
		float cracks=noise(p*3.1+vec2(h*.075,h*.017));
		vec2 fault=fract(p*1.27+.26*bed+.115*streak+.048*grit+vec2(.045,-.021)*h)-.5;
		float split=min(abs(fault.x),abs(fault.y));
		float fissure=(1.-smoothstep(.0,.045,split))*smoothstep(.24,.63,cracks);
		float stone=.68+.41*cracks+.16*grit+.09*smoothstep(.22,.46,fract(h))-.12*seam-.34*fissure;
		c*=mix(stone,dust,smoothstep(.48,.97,normal.z));
		c+=vec3(.11,.085,.043)*smoothstep(.72,.86,streak*.6+grit*.4);
	}else if(material==9){
		c=sampleSprite(u_atlas,surface.zw,color.xy).rgb;
		if(abs(normal.y)>.9)c*=1.35;
		c=mix(c,vec3(1.,.72,.35),surface.y);
	}else{
		// Interpolated tile IDs can land just below an integer on WebGL.
		int id=int(color.z+.5);
		// Floor bevels below the circus walls continue the carpet or tiles.
		if(u_world==3 && material==4 && normal.z>.99) material=id==1?6:1;
		ivec2 cell=ivec2(color.xy+.5)*32;
		// Differentiate the continuous coordinates before wrapping the repeating fill.
		vec2 local=(material==5 ? pos.xy*.63 : surface.zw)*32.;
		vec2 filtered=pixelArtTexels(local);
		if(material==5){
			local=mod(local,32.);
			filtered=mod(filtered,32.);
		}
		ivec2 pixel=clamp(ivec2(local),ivec2(0),ivec2(31));
		c=sampleTile(u_tiles,vec2(cell),filtered);
		if(u_world==2 && (id==750 || id==832)) c=ashlar(pos,normal);
		else if(u_world==2 && id==663) c=parquet(pos.xy);
		else if(u_world==2 && id==670) c=royalTile(pos.xy);
		else if(u_world==3 && material==1 && ((id>=322 && id<=324) || id==344 || id==447 || (id>=868 && id<=871))) c=circusFloor(id);
		else if(u_world==3 && (id==382 || id==767)) c=circusFloor(id);
		else if(u_world==4 && (id==444 || id==339)) c=baize(id==339);
		else if(material==19){
			// The original box fronts include a painted vertical shadow.
			// Lift the dark end before the real walls cast their shadows.
			float side=step(282.,color.z);
			float ink=smoothstep(.04,.18,max(max(c.r,c.g),c.b)-min(min(c.r,c.g),c.b));
			vec3 wood=mix(vec3(.92,.78,.62),c, .84-side*.32);
			vec3 printColor=c*(1.+side*(.29+surface.w*.49));
			c=mix(wood,printColor,ink)*vec3(1.09,1.,.84);
		}
		else if(material==2) c=water(pos.xy,c);
		else if(material==7) c=pitch(pos.xy);
		else c=terrainColor(cell,pixel,c,pos.xy,material==6 || material==5);
		if(material==5)c=c*vec3(.48,.59,.78)+vec3(.025,.01,.07);
		if(material==3) c*=.69+.38*(1.-surface.w);
		if(material==4) c*=1.13;
		if(u_world==3 && material==6 && terrainMask>.5) c=slime(pos.xy,surface.zw,int(terrainMask+.5),c);
		if(u_world==4 && material==1 && id>=603 && id<=851) c=galleryTrack(c);
		if(u_world==4 && (id==319 || id==320) && normal.z>.99){
			c=galleryTile(pos,id==319?1.:0.);
			if(terrainMask>.5){
				int cellIndex=int(terrainMask+.5)-1;
				vec2 offset=vec2(cellIndex%4,cellIndex/4)+surface.zw-vec2(2.,1.5);
				// Turn the upright print onto its side with a slight tilt.
				const float angle=radians(82.8);
				vec2 p=mat2(cos(angle),-sin(angle),sin(angle),cos(angle))*offset;
				c=sevenOfDiamonds(c,p);
			}else if(terrainMask<-.5){
				c=sandPit(c,pos.xy,surface.zw,int(.5-terrainMask));
			}
		}
		if(u_world==3 && (id>=165 && id<=195 || id==211 || id==233)) emission=.50;
		if(u_world==4 && (id==82 || id==62)) emission=.21;
	}
	float cloud=noise(pos.xy*.32+u_time*.027);
	float lit=sunlight(pos);
	vec3 n=normalize(normal);
	float diffuse=max(0.,dot(n,keyLight()));
	vec3 illumination=u_ambient+u_direct*lit*(.24+.72*diffuse)*(.68+.55*cloud);
	if(u_world==2){
		// Indigo skylight and cool pools of moonlight. Low sun still catches
		// west-facing bevels, treetops and the crowns of the towers.
		float moon=lit*(.16+.84*diffuse)*(.49+.66*cloud);
		float west=max(0.,dot(n,normalize(vec3(-1.,.12,.14))));
		float rim=lit*west*(.40+.60*smoothstep(0.,3.8,pos.z));
		illumination=u_ambient+u_direct*moon+vec3(.78,.32,.14)*rim;
		// Carry blue sky into the shaded sides of brown wood and foliage.
		float value=dot(c,vec3(.30,.58,.12));
		c=mix(c,vec3(value),.16);
		// Keep the lantern glass bright even inside deep castle shadows.
		emission*=1.+.42*smoothstep(.65,1.,emission);
		illumination+=vec3(.09,.01,.04)*smoothstep(1.,4.,pos.z);
	}
	vec3 result=c*(illumination+.78*emission);
	if(u_world==0) plazaLight(result,c,n,material,lit);
	else if(u_world==1) candyLight(result,c,n,material,lit);
	else if(u_world==3) carnivalLight(result,c,n,material,lit);
	else if(u_world==4) galleryLight(result,c,n,material,lit);
	if(material!=0 && material!=16 && material!=20){
		result+=u_glow_strength*u_lamp*surface.y*(.94+.06*sin(u_time*5.2));
	}
	if(u_world==2) result+=blastLight(pos)*(.23+.82*c);
	// Brief, directed muzzle light.
	vec3 muzzle=delta-vec3(u_flash.xy,0.);
	result+=u_glow_strength*vec3(.46,.22,.07)*u_flash.z*max(0.,1.-dot(muzzle,muzzle)*.48);
	float depth=1./gl_FragCoord.w;
	float mist=u_world==2 ? smoothstep(1.03,1.62,depth/u_distance) : smoothstep(1.02,1.82,depth/u_distance);
	result=mix(result,u_mist.rgb,mist*u_mist.a);
	// The opaque scene's spare alpha channel marks exposed tar for heat shimmer.
	frag=vec4(result,material==7 ? 0. : 1.);
}
#endif
