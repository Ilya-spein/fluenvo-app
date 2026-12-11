(async () => {
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const say = async (m) => { document.title = m; await wait(200); };
  await wait(2000);
  await say(`secure=${isSecureContext} gUM=${!!navigator.mediaDevices?.getUserMedia} MR=${typeof MediaRecorder} RTC=${typeof RTCPeerConnection}`);
  for (const m of ['audio/webm;codecs=opus', 'audio/webm', 'audio/ogg;codecs=opus', 'audio/mp4'])
    await say(`${m} ${window.MediaRecorder?.isTypeSupported(m)}`);
  await say('asking for microphone');
  try {
    const stream = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: true, noiseSuppression: true, autoGainControl: true } });
    const track = stream.getAudioTracks()[0];
    await say(`GRANTED state=${track.readyState} muted=${track.muted}`);
    // A blocked microphone gives exact zeros; a live one always has some noise.
    const ctx = new AudioContext();
    const an = ctx.createAnalyser();
    ctx.createMediaStreamSource(stream).connect(an);
    const buf = new Float32Array(an.fftSize);
    let peak = 0;
    const timer = setInterval(() => {
      an.getFloatTimeDomainData(buf);
      for (const v of buf) peak = Math.max(peak, Math.abs(v));
    }, 50);
    const rec = new MediaRecorder(stream);
    let size = 0;
    rec.ondataavailable = (e) => { size += e.data.size; };
    rec.start(250);
    await wait(3000);
    rec.stop();
    await wait(500);
    clearInterval(timer);
    await say(`audioContext=${ctx.state} peak=${peak}`);
    await say(`recorded ${size} bytes ${rec.mimeType}`);
    stream.getTracks().forEach((t) => t.stop());
  } catch (e) { await say(`FAILED ${e.name}: ${e.message}`); }
  window.open('http://127.0.0.1:47653/opened-from-fluenvo', '_blank');
  await wait(500);
  await say('DONE');
})();
