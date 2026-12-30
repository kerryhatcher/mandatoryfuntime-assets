
// Preview sunlight, ambient sky and GGX highlights in linear light.
uniform float seconds;
uniform vec3 cameraPosition;
in vec3 pos, nor, gamePoint;
in vec4 tintValue;
layout(location=0) out vec4 outColor;
void main(){
    vec3 toEye = cameraPosition - pos;
    vec3 n = normalize(gl_FrontFacing ? nor : -nor);
    Surface s = mft_surface(gamePoint,n,tintValue,gamePoint+toEye,seconds);
    vec3 v = normalize(toEye);
    vec3 l = normalize(vec3(.6,1.,.4));
    vec3 h = normalize(l + v);
    float nl = max(dot(s.normal,l),0.);
    float nv = max(dot(s.normal,v),.001);
    float nh = max(dot(s.normal,h),0.);
    float a2 = pow(s.roughness,4.);
    float d = a2 / max(1e-8,3.141593*pow(nh*nh*(a2-1.)+1.,2.));
    float k = pow(s.roughness+1.,2.)*.125;
    float visibility = .25 / (mix(nl,1.,k)*mix(nv,1.,k));
    float f0 = .16*s.reflectance*s.reflectance;
    float f = mix(f0,1.,pow(1.-max(dot(v,h),0.),5.));
    vec3 lit = s.emission + .65*s.colour + vec3(2.4,2.18,1.77)*nl*
        (s.colour*(1.-f)/3.141593+f*d*visibility);
    outColor = vec4(mix(12.92*lit,1.055*pow(max(lit,vec3(0.)),vec3(1./2.4))-.055,
        step(vec3(.0031308),lit)),1.);
}
