import { onBeforeUnmount, ref } from 'vue'
import { TeleggoService } from '../../../bindings/teleggo'
import { useTelegramStore } from '../../stores/telegram'

const WAVE_BARS = 28
// Chromium-based WebViews cannot record OGG/Opus; pick whatever the engine
// supports and fall back to a regular file when it is not a voice-note format.
const VOICE_MIME_CANDIDATES = [
  'audio/ogg;codecs=opus',
  'audio/ogg',
  'audio/webm;codecs=opus',
  'audio/webm',
  'audio/mp4',
]

// Voice note recording + waveform visualisation. Extracted from ChatView so the
// media logic doesn't share a 1900-line file with the message list.
export function useVoiceRecording() {
  const tg = useTelegramStore()
  const isRecordingVoice = ref(false)
  const recordingSeconds = ref(0)
  const recordingWave = ref<number[]>(Array.from({ length: WAVE_BARS }, () => 18))
  let mediaRecorder: MediaRecorder | null = null
  let recordingStream: MediaStream | null = null
  let recordingChunks: BlobPart[] = []
  let recordingTimer: ReturnType<typeof setInterval> | undefined
  let waveAudioCtx: AudioContext | null = null
  let waveAnalyser: AnalyserNode | null = null
  let waveRaf: number | undefined
  let waveLastTick = 0

  function formatRecTime(sec: number): string {
    const m = Math.floor(sec / 60)
    const s = sec % 60
    return `${m}:${String(s).padStart(2, '0')}`
  }

  function stopWaveform() {
    if (waveRaf !== undefined) cancelAnimationFrame(waveRaf)
    waveRaf = undefined
    waveAnalyser = null
    if (waveAudioCtx) {
      try {
        void waveAudioCtx.close()
      } catch {
        // already closed
      }
      waveAudioCtx = null
    }
  }

  function startWaveform(stream: MediaStream) {
    stopWaveform()
    recordingWave.value = Array.from({ length: WAVE_BARS }, () => 18)
    try {
      const AudioCtx = window.AudioContext || (window as any).webkitAudioContext
      if (!AudioCtx) return
      waveAudioCtx = new AudioCtx()
      const source = waveAudioCtx.createMediaStreamSource(stream)
      waveAnalyser = waveAudioCtx.createAnalyser()
      waveAnalyser.fftSize = 64
      source.connect(waveAnalyser)
      const data = new Uint8Array(waveAnalyser.frequencyBinCount)
      const tick = (now: number) => {
        if (!waveAnalyser || !isRecordingVoice.value) return
        if (now - waveLastTick >= 85) {
          waveLastTick = now
          waveAnalyser.getByteFrequencyData(data)
          let sum = 0
          for (let i = 0; i < data.length; i++) sum += data[i]
          const avg = data.length ? sum / data.length : 0
          const level = Math.max(16, Math.min(100, Math.round(16 + (avg / 140) * 84)))
          recordingWave.value = [...recordingWave.value.slice(1), level]
        }
        waveRaf = requestAnimationFrame(tick)
      }
      waveRaf = requestAnimationFrame(tick)
    } catch {
      // ignore Web Audio errors
    }
  }

  function pickRecordingMime(): string {
    if (typeof MediaRecorder === 'undefined' || typeof MediaRecorder.isTypeSupported !== 'function') return ''
    return VOICE_MIME_CANDIDATES.find((type) => MediaRecorder.isTypeSupported(type)) ?? ''
  }

  function stopRecordingTracks() {
    stopWaveform()
    recordingStream?.getTracks().forEach((track) => track.stop())
    recordingStream = null
  }

  function cancelVoiceRecording() {
    if (recordingTimer) clearInterval(recordingTimer)
    recordingTimer = undefined
    if (mediaRecorder && mediaRecorder.state !== 'inactive') {
      recordingChunks = []
      mediaRecorder.onstop = null
      try {
        mediaRecorder.stop()
      } catch {
        // already stopped
      }
    }
    mediaRecorder = null
    stopRecordingTracks()
    isRecordingVoice.value = false
    recordingSeconds.value = 0
  }

  async function toggleVoiceRecording() {
    if (isRecordingVoice.value && mediaRecorder) {
      mediaRecorder.stop()
      return
    }
    if (!navigator.mediaDevices?.getUserMedia) {
      tg.notifyError('Микрофон недоступен')
      return
    }
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true })
      const mime = pickRecordingMime()
      recordingChunks = []
      recordingStream = stream
      const recorder = mime ? new MediaRecorder(stream, { mimeType: mime }) : new MediaRecorder(stream)
      mediaRecorder = recorder
      const actualMime = recorder.mimeType || mime || 'audio/webm'
      recorder.ondataavailable = (ev) => {
        if (ev.data.size > 0) recordingChunks.push(ev.data)
      }
      recorder.onstop = async () => {
        const chatId = tg.activeChatId
        stopRecordingTracks()
        if (recordingTimer) clearInterval(recordingTimer)
        recordingTimer = undefined
        const dur = recordingSeconds.value
        const chunks = recordingChunks
        recordingChunks = []
        mediaRecorder = null
        isRecordingVoice.value = false
        recordingSeconds.value = 0
        if (!chatId) return
        const blob = new Blob(chunks, { type: actualMime })
        if (blob.size < 100) return
        const isOgg = actualMime.includes('ogg')
        const ext = isOgg ? 'ogg' : actualMime.includes('mp4') ? 'm4a' : 'webm'
        try {
          const buf = new Uint8Array(await blob.arrayBuffer())
          let bin = ''
          for (let i = 0; i < buf.length; i++) bin += String.fromCharCode(buf[i])
          const b64 = btoa(bin)
          const path = await TeleggoService.SaveTempFileBase64(`voice_${Date.now()}.${ext}`, b64)
          if (!path) return
          if (isOgg || path.toLowerCase().endsWith('.ogg')) {
            await tg.sendVoiceNote(chatId, path, Math.max(1, dur))
          } else {
            await tg.sendDocument(path, '')
          }
        } catch (e) {
          tg.notifyError(e instanceof Error ? e.message : String(e))
        }
      }
      recorder.start()
      isRecordingVoice.value = true
      recordingSeconds.value = 0
      startWaveform(stream)
      recordingTimer = setInterval(() => { recordingSeconds.value++ }, 1000)
    } catch {
      stopRecordingTracks()
      tg.notifyError('Нет доступа к микрофону')
    }
  }

  onBeforeUnmount(cancelVoiceRecording)

  return {
    isRecordingVoice,
    recordingSeconds,
    recordingWave,
    formatRecTime,
    cancelVoiceRecording,
    toggleVoiceRecording,
  }
}
