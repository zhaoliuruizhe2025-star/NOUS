import type * as THREE from 'three';

/** Visual-only world objects. None are raycast as a cognition or written to storage. */
export function createCosmos(T: typeof THREE, scene: THREE.Scene, extent: number) {
  let seed = 0x4c495645;
  const random=()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296;};
  const pixels=new Uint8Array(32*32*4);
  for(let y=0;y<32;y++)for(let x=0;x<32;x++){
    const radius=Math.hypot(x-15.5,y-15.5)/15.5,offset=(y*32+x)*4;
    pixels[offset]=pixels[offset+1]=pixels[offset+2]=255;
    pixels[offset+3]=Math.round(255*Math.pow(Math.max(0,1-radius),2));
  }
  const dotTexture=new T.DataTexture(pixels,32,32,T.RGBAFormat);dotTexture.magFilter=T.LinearFilter;dotTexture.minFilter=T.LinearFilter;dotTexture.needsUpdate=true;
  const starLayers: THREE.Points[]=[];
  for(const [depth,count,size,opacity] of [[2.4,360,1.8,.44],[3.8,280,2.4,.55],[5.6,200,3.1,.64]] as const){
    const radius=Math.max(38,extent*depth), positions=new Float32Array(count*3),colors=new Float32Array(count*3);
    for(let i=0;i<count;i++){
      const z=random()*2-1,angle=random()*Math.PI*2,r=radius*(.73+random()*.27),xy=Math.sqrt(1-z*z);
      positions.set([r*xy*Math.cos(angle),r*xy*Math.sin(angle),r*z],i*3);
      const cool=random();colors.set([.55+cool*.28,.65+cool*.23,.87+cool*.12],i*3);
    }
    const geometry=new T.BufferGeometry();geometry.setAttribute('position',new T.BufferAttribute(positions,3));geometry.setAttribute('color',new T.BufferAttribute(colors,3));
    const points=new T.Points(geometry,new T.PointsMaterial({size,map:dotTexture,alphaTest:.025,vertexColors:true,transparent:true,opacity,depthWrite:false,sizeAttenuation:false}));
    scene.add(points);starLayers.push(points);
  }
  // Sparse blue-violet distant dust: actual particles with their own world positions.
  const dust=new Float32Array(180*3),dustColors=new Float32Array(180*3);
  for(let i=0;i<180;i++){
    const theta=random()*Math.PI*2,phi=(random()-.5)*.48,r=Math.max(32,extent*4.3)*(0.75+random()*.5);
    dust.set([Math.sin(theta)*r,Math.sin(phi)*r*.7,-Math.cos(theta)*r],i*3);
    dustColors.set([.28+random()*.18,.26+random()*.13,.50+random()*.18],i*3);
  }
  const dustGeometry=new T.BufferGeometry();dustGeometry.setAttribute('position',new T.BufferAttribute(dust,3));dustGeometry.setAttribute('color',new T.BufferAttribute(dustColors,3));
  const dustPoints=new T.Points(dustGeometry,new T.PointsMaterial({size:8,map:dotTexture,vertexColors:true,opacity:.095,transparent:true,depthWrite:false,sizeAttenuation:false}));
  scene.add(dustPoints);
  // Distant, low-contrast haze is anchored in world space and changes with parallax.
  const haze = ([[-1.35,.5,-3.1,0x666b9b,.045,2.4],[1.8,-.7,-4,0x536b91,.038,2.9],[.2,1.5,-3.6,0x745d8b,.03,1.9]] as const).map(([x,y,z,color,opacity,scale])=>{
    const cloud=new T.Sprite(new T.SpriteMaterial({map:dotTexture,color,opacity,transparent:true,depthWrite:false}));
    cloud.position.set(x*extent,y*extent,z*extent);cloud.scale.setScalar(scale*extent);scene.add(cloud);return cloud;
  });
  const meteors: {line: THREE.LineSegments;material:THREE.LineBasicMaterial;head:THREE.Sprite;headMaterial:THREE.SpriteMaterial;born:number;life:number;start:THREE.Vector3;end:THREE.Vector3}[]=[];
  let nextMeteor=performance.now()+12000+random()*18000;
  const clearMeteor=(index:number)=>{
    const m=meteors[index];scene.remove(m.line,m.head);m.line.geometry.dispose();m.material.dispose();m.headMaterial.dispose();meteors.splice(index,1);
  };
  const update=(time:number,reduced:boolean)=>{
    if(reduced){for(let i=meteors.length-1;i>=0;i--)clearMeteor(i);nextMeteor=Math.max(nextMeteor,time+12000);return false;}
    for(let i=meteors.length-1;i>=0;i--){const m=meteors[i],t=(time-m.born)/m.life;
      if(t>=1){clearMeteor(i);continue;}
      const fade=Math.sin(Math.PI*t);
      m.material.opacity=.68*fade;
      m.headMaterial.opacity=.75*fade;
      m.line.position.copy(m.start).lerp(m.end,Math.max(0,t));
      m.head.position.copy(m.line.position);
    }
    if(time<nextMeteor)return meteors.length>0;
    nextMeteor=time+12000+random()*18000;
    const roll=random(),count=roll<.03?3:roll<.20?2:1;
    for(let i=0;i<count&&meteors.length<3;i++){
      const horizontal=random()<.78,side=random()<.5?-1:1,offset=(random()-.5)*extent*1.35,z=-extent*(.35+random()*1.15);
      const start=horizontal?new T.Vector3(side*extent*1.45,offset,z):new T.Vector3(offset,side*extent*1.15,z);
      const end=horizontal?new T.Vector3(-side*extent*1.45,offset+(random()-.5)*extent*.6,z-extent*.15):new T.Vector3(offset+(random()-.5)*extent*.6,-side*extent*1.15,z-extent*.15);
      const direction=end.clone().sub(start).normalize(),tail=extent*(.46+random()*.2),coordinates:number[]=[],colors:number[]=[];
      for(let segment=0;segment<10;segment++)for(const fraction of [segment/10,(segment+1)/10]){
        const point=direction.clone().multiplyScalar(-tail*fraction);coordinates.push(point.x,point.y,point.z);
        const fade=(1-fraction)**1.7;colors.push(.55*fade,.69*fade,.88*fade);
      }
      const geo=new T.BufferGeometry();geo.setAttribute('position',new T.Float32BufferAttribute(coordinates,3));geo.setAttribute('color',new T.Float32BufferAttribute(colors,3));
      const mat=new T.LineBasicMaterial({vertexColors:true,transparent:true,opacity:0,depthWrite:false});
      const line=new T.LineSegments(geo,mat);line.position.copy(start);scene.add(line);
      const headMaterial=new T.SpriteMaterial({map:dotTexture,color:0xb7d1ed,transparent:true,opacity:0,depthWrite:false});
      const head=new T.Sprite(headMaterial);head.position.copy(start);head.scale.setScalar(extent*.12);scene.add(head);
      meteors.push({line,material:mat,head,headMaterial,born:time,life:1450+random()*650,start,end});
    }
    return meteors.length>0;
  };
  return {update,dispose(){for(let i=meteors.length-1;i>=0;i--)clearMeteor(i);for(const layer of starLayers){scene.remove(layer);layer.geometry.dispose();(layer.material as THREE.Material).dispose();}for(const cloud of haze){scene.remove(cloud);cloud.material.dispose();}scene.remove(dustPoints);dustGeometry.dispose();(dustPoints.material as THREE.Material).dispose();dotTexture.dispose();}};
}
