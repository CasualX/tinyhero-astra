#version unified 330 core, 300 es
#ifdef GLSL_ES
precision highp float;
precision highp sampler2D;
#endif
VARYING vec2 uv;
flat VARYING vec2 frameX;
VARYING vec4 tint;
VARYING float kind;
VARYING vec3 worldPos;
VARYING vec3 normal;
#ifdef VERTEX_SHADER
in vec3 a_pos;
in vec2 a_uv;
in vec2 a_frame_x;
in vec4 a_tint;
in float a_kind;
in vec3 a_normal;
#ifdef INSTANCED
in vec3 a_origin;
#endif
uniform mat4 u_transform;
void main(){
	worldPos=a_pos;
#ifdef INSTANCED
	worldPos+=a_origin;
#endif
	gl_Position=u_transform*vec4(worldPos,1.);
	tint=a_tint;
	kind=a_kind;
	normal=a_normal;
	uv=a_uv;
	frameX=a_frame_x;
}
#endif
#ifdef FRAGMENT_SHADER
#include "pixelart.glsl"
#include "grain.glsl"
uniform sampler2D u_atlas;
uniform int u_world;
uniform int u_silhouette;
uniform vec3 u_view;
uniform vec3 u_eye;
uniform float u_time;
#include "lighting.glsl"
#include "canopy.glsl"
#include "stage_light.glsl"
#include "gallery_light.glsl"
#include "hydrant.glsl"
#include "blast.glsl"
#include "sand.glsl"
// Two round counters cut out of the black numeral. Projecting the
// local XY coordinates onto the ball prints both faces without a UV seam.
vec3 eightBall(vec3 n,float sun){
	vec2 p=uv/.54;
	float aa=clamp(.65*length(fwidth(p)),.012,.11);
	float disc=1.-smoothstep(.96-aa,.96+aa,length(p));
	float top=length(p-vec2(0.,.26));
	float bottom=length(p+vec2(0.,.245));
	float ink=min(max(top-.326,.135-top),max(bottom-.374,.161-bottom));
	float number=1.-smoothstep(-aa,aa,ink);

	vec3 view=normalize(u_eye-worldPos);
	vec3 r=reflect(-view,n);
	float lit=clamp(.54+n.z*.45-.23*n.x,0.,1.);
	vec3 resin=mix(vec3(.004,.003,.012),vec3(.057,.058,.103),lit*lit);
	// The dark shell picks up a green reflection from the baize and a
	// cool rim from the room. Specular highlights stay in world space.
	float rim=pow(1.-clamp(dot(view,n),0.,1.),3.);
	resin+=vec3(.006,.106,.064)*smoothstep(.33,.9,-r.z);
	resin+=vec3(.18,.24,.35)*rim*smoothstep(-.52,.17,n.z);
	vec3 ivory=vec3(1.,.959,.86)*(.38+.65*lit);
	vec3 c=mix(resin,ivory,disc*(1.-number));
	float softbox=max(0.,dot(r,normalize(vec3(-.57,-.19,.80))));
	float shine=.265*pow(softbox,10.)+1.06*pow(softbox,103.);
	float edge=pow(max(0.,dot(r,normalize(vec3(.91,.40,.03)))),54.);
	c+=vec3(.46,.69,1.)*edge*.66+vec3(1.,.97,.91)*shine;
	c+=galleryRim(r)*.72;
	return c*mix(.68,1.,sun)*smoothstep(-1.25,-.27,n.z);
}

vec4 liquidDrop(){
	float r=dot(uv,uv);
	if(r>1.) discard;
	bool caramel=u_world==1;
	vec3 dark=caramel?vec3(.47,.13,.04):vec3(.05,.46,.91);
	vec3 light=caramel?vec3(1.,.60,.19):vec3(.48,.97,1.);
	vec3 c=mix(dark,light,.5+.5*uv.y);
	if(length(uv+vec2(.21,.36))<.45)c=caramel?vec3(1.,.92,.59):vec3(.96,1.,1.);
	return vec4(c,1.);
}

out vec4 frag;
void main(){
	if(kind< -2.5){
		if(u_silhouette!=0) discard;
		if(kind< -6.5) frag=fireball(uv,tint);
		else if(kind< -5.5) frag=sandPrint(worldPos.xy,uv,tint);
		else if(kind< -4.5) frag=liquidDrop();
		else if(kind< -3.5) frag=puddle();
		else frag=waterJet();
		return;
	}
	vec3 sunPosition=shadowCoords(worldPos);
	if(kind>3.5){
		if(u_silhouette!=0){
			// Several layers of shell or leaves can cover a single pixel.
			frag=vec4(mix(tint.rgb,vec3(.62,.87,1.),.43),.22);
			return;
		}
		float sun=step(sunPosition.z-.003,texture(u_shadow,sunPosition.xy).r);
		vec3 n=normalize(normal);
		int finish=int(kind-3.5);
		if(finish==9){
			frag=vec4(mix(eightBall(n,sun),vec3(1.),tint.a),1.);
			return;
		}
		if(finish>=10){
			vec3 eye=normalize(u_eye-worldPos);
			vec3 r=reflect(-eye,n);
			float softbox=max(0.,dot(r,normalize(vec3(-.72,.1,.79))));
			float strip=pow(max(0.,dot(r,normalize(vec3(.82,.31,.16)))),38.);
			float glint=pow(softbox,50.)+.52*strip;
			if(finish==12){
				// Single transparent surface, with a bright edge at grazing angles.
				float facing=dot(eye,n);
				if(facing<=0.) discard;
				float rim=pow(1.-facing,2.);
				frag=vec4(mix(tint.rgb,vec3(1.),glint),.085+.75*rim+.91*glint);
			}else if(finish==11){
				// Colored glass bulbs keep their hue even in the shade.
				float light=.62+.52*max(0.,dot(n,eye));
				frag=vec4(tint.rgb*light+.76*glint,1.);
			}else{
				float sky=smoothstep(-.32,.68,r.z);
				vec3 silver=mix(vec3(.36,.40,.56),vec3(1.05,1.,.96),sky);
				silver+=.45*pow(softbox,5.)+.27*pow(1.-abs(r.z),5.);
				if(u_world==4) silver+=galleryRim(r)*.87;
				vec3 metal=(silver*tint.rgb+glint)*mix(.65,1.,sun);
				frag=vec4(mix(metal,vec3(1.),tint.a),1.);
			}
			return;
		}
		// The inner face of a leaf is exposed when the plant opens.
		vec3 view=u_view;
		if(dot(n,view)<0.)n=-n;
		vec3 light=keyLight();
		float diffuse=max(0.,dot(n,light));
		float shine=pow(max(0.,dot(n,normalize(light+view))),24.);
		vec3 fill=u_ambient;
		if(u_world==0) sun*=.58+.42*canopy(worldPos.xy+u_sun_slope*worldPos.z);
		if(u_world==3) fill+=stageLight(worldPos)*.62+vec3(.05,.11,.08);
		if(u_world==4) fill+=galleryWash(worldPos)*.84+vec3(.12,.10,.08);
		vec3 lit=modelPaint(tint.rgb,uv,finish)*(fill+sun*u_direct*diffuse);
		// Matte crumb and hard sugar shells catch very different highlights.
		if(finish==5) shine*=.12;
		if(finish==6) shine+=2.6*pow(shine,4.);
		lit+=sun*shine*vec3(.23,.20,.14);
		if(u_world==4) lit+=galleryRim(reflect(-view,n))*.25;
		if(u_world==2) lit+=blastLight(worldPos)*(.14+.72*tint.rgb);
		frag=vec4(mix(lit,vec3(1.),tint.a),1.);
		return;
	}
	if (u_silhouette!=0 && abs(kind)>.5) discard;
	if (kind<.5) {
		vec4 texel=sampleSprite(u_atlas,uv,frameX);
		if(texel.a<.5)discard;
		if(kind< -1.5){frag=texel*tint;return;}
		if(u_silhouette!=0){
			if(normal.z<0.) discard;
			frag=vec4(mix(texel.rgb,vec3(.62,.87,1.),.43),.78);
			return;
		}
		float sun=step(sunPosition.z-.003,texture(u_shadow,sunPosition.xy).r);
		vec3 lit=texel.rgb*mix(vec3(.79,.84,.97),vec3(1.02,1.,.98),sun);
		// A lighter touch on pixel art keeps outlines and team colors legible.
		if(u_world==0){
			float opening=canopy(worldPos.xy+u_sun_slope*worldPos.z);
			lit=texel.rgb*mix(vec3(.77,.86,.87),vec3(1.09,1.,.88),sun*(.35+.65*opening));
		}else if(u_world==1){
			lit=texel.rgb*mix(vec3(.92,.83,.97),vec3(1.04,.98,1.),sun);
		}else if(u_world==2){
			vec3 sky=mix(vec3(.72,.71,.96),vec3(.97,.88,1.),sun);
			lit=texel.rgb*sky+vec3(.035,.024,.10)*texel.g*(1.-texel.rgb);
			lit+=blastLight(worldPos)*(.06+.55*texel.rgb);
		}else if(u_world==3){
			vec3 fill=mix(vec3(.84,.72,.90),vec3(.97,.88,.88),sun);
			lit=texel.rgb*(fill+.31*stageLight(worldPos));
		}else if(u_world==4){
			vec3 fill=mix(vec3(.78,.76,.93),vec3(.96,.93,.99),sun);
			lit=texel.rgb*(fill+.36*galleryWash(worldPos));
		}
		// Retint the grey splash and ring pixels in chocolate and tar.
		if(tint.r<1. && abs(texel.r-texel.b)<.08) lit*=tint.rgb;
		frag=vec4(mix(lit,vec3(1.),tint.a),1.);
	} else if (kind<1.5) {
		float d=max(0.,1.-dot(uv,uv));
		frag=vec4(tint.rgb,tint.a*d*d);
		if(frag.a<.012) discard;
	} else if (kind<2.5) frag=tint;
	else {
		float r=length(uv);
		float width=max(.065,.82*fwidth(r));
		float ring=1.-smoothstep(.012,width,abs(r-.86+.024*sin(uv.x*9.+uv.y*5.)));
		frag=vec4(tint.rgb,tint.a*ring);
	}
}
#endif
