// voice.js の後ろにつなげて、音声スレッドで動かす
registerProcessor('voice',class extends AudioWorkletProcessor{
 constructor(o){super();this.v=new Voice(o.processorOptions.bytes,sampleRate,m=>this.port.postMessage(m));this.port.onmessage=e=>this.v.told(e.data)}
 process(_,[o]){this.v.run(o[0].length,o[0],o[1]||new Float32Array(o[0].length));return true}});
