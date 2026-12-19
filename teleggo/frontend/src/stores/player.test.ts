import { afterAll, beforeAll, beforeEach, describe, expect, mock, test } from 'bun:test'
import { nextTick, reactive } from 'vue'
import { createPinia, setActivePinia } from 'pinia'

const profileAudioUrls = reactive<Record<number, string>>({})
const downloadCalls: any[] = []

mock.module('./telegram', () => ({
  useTelegramStore: () => ({
    profileAudioUrls,
    downloadProfileAudio: (track: any) => downloadCalls.push(track),
  }),
}))

class FakeAudio {
  static instances: FakeAudio[] = []
  src = ''
  currentTime = 0
  duration = 0
  volume = 1
  muted = false
  paused = true
  playCalls = 0
  pauseCalls = 0
  listeners: Record<string, (() => void)[]> = {}

  constructor() {
    FakeAudio.instances.push(this)
  }

  addEventListener(type: string, cb: () => void) {
    ;(this.listeners[type] ||= []).push(cb)
  }

  emit(type: string) {
    for (const cb of this.listeners[type] || []) cb()
  }

  play() {
    this.playCalls += 1
    this.paused = false
    this.emit('play')
    return Promise.resolve()
  }

  pause() {
    this.pauseCalls += 1
    this.paused = true
    this.emit('pause')
  }
}

beforeAll(() => {
  ;(globalThis as any).Audio = FakeAudio
  ;(globalThis as any).window = { location: { origin: 'http://localhost' } }
})

afterAll(() => {
  delete (globalThis as any).Audio
  delete (globalThis as any).window
})

import { usePlayerStore } from './player'

function track(id: number, extra: Record<string, any> = {}) {
  return {
    fileId: id,
    title: `Track ${id}`,
    performer: 'Artist',
    duration: 100,
    size: 1000,
    audioUrl: `/tdmedia/?id=${id}`,
    downloading: false,
    ...extra,
  }
}

function currentAudio(): FakeAudio {
  const audio = FakeAudio.instances.at(-1)
  if (!audio) throw new Error('Audio element was not created')
  return audio
}

beforeEach(() => {
  FakeAudio.instances = []
  downloadCalls.length = 0
  for (const key of Object.keys(profileAudioUrls)) delete profileAudioUrls[key]
  setActivePinia(createPinia())
})

describe('player: simple controls', () => {
  test('starts idle and cycles voice playback rate', () => {
    const player = usePlayerStore()
    expect(player.currentTrack).toBeNull()
    expect(player.progress).toBe(0)

    player.cycleVoicePlaybackRate()
    expect(player.voicePlaybackRate).toBe(1.5)
    player.cycleVoicePlaybackRate()
    expect(player.voicePlaybackRate).toBe(2)
    player.cycleVoicePlaybackRate()
    expect(player.voicePlaybackRate).toBe(1)
  })

  test('cycles repeat modes and toggles shuffle', () => {
    const player = usePlayerStore()
    expect(player.repeatMode).toBe('off')
    player.cycleRepeat()
    expect(player.repeatMode).toBe('all')
    player.cycleRepeat()
    expect(player.repeatMode).toBe('one')
    player.cycleRepeat()
    expect(player.repeatMode).toBe('off')

    player.toggleShuffle()
    expect(player.shuffle).toBe(true)
    player.toggleShuffle()
    expect(player.shuffle).toBe(false)
  })

  test('setVolume clamps the value, unmutes and applies it to the audio element', () => {
    const player = usePlayerStore()
    player.playQueue([track(1)], 0)
    const audio = currentAudio()

    player.setVolume(2)
    expect(player.volume).toBe(1)
    expect(audio.volume).toBe(1)

    player.setVolume(-1)
    expect(player.volume).toBe(0)
    expect(audio.volume).toBe(0)

    player.toggleMute()
    expect(player.muted).toBe(true)
    expect(audio.muted).toBe(true)
    expect(audio.volume).toBe(0)

    player.setVolume(0.4)
    expect(player.muted).toBe(false)
    expect(audio.muted).toBe(false)
    expect(audio.volume).toBeCloseTo(0.4)
  })

  test('toggleMute applies mute to the audio element', () => {
    const player = usePlayerStore()
    player.playQueue([track(1)], 0)
    const audio = currentAudio()
    player.toggleMute()
    expect(audio.muted).toBe(true)
    expect(audio.volume).toBe(0)
    player.toggleMute()
    expect(audio.muted).toBe(false)
    expect(audio.volume).toBe(1)
  })
})

describe('player: queue and playback', () => {
  test('playQueue ignores invalid indexes and copies the queue', () => {
    const player = usePlayerStore()
    player.playQueue([], 0)
    player.playQueue([track(1)], -1)
    player.playQueue([track(1)], 5)
    expect(player.currentTrack).toBeNull()

    const tracks = [track(1), track(2)]
    player.playQueue(tracks, 1)
    expect(player.queue).toHaveLength(2)
    expect(player.queue[1]).not.toBe(tracks[1])
    expect(player.currentIndex).toBe(1)
    expect(player.currentTrack?.fileId).toBe(2)
    expect(player.duration).toBe(100)
    expect(currentAudio().src).toBe('/tdmedia/?id=2')
    expect(currentAudio().playCalls).toBe(1)
    expect(player.isPlaying).toBe(true)
  })

  test('playQueue on the current track toggles playback instead of restarting', () => {
    const player = usePlayerStore()
    player.playQueue([track(1), track(2)], 0)
    const audio = currentAudio()
    expect(audio.playCalls).toBe(1)

    player.playQueue([track(1), track(2)], 0)
    expect(audio.pauseCalls).toBe(1)
    expect(player.isPlaying).toBe(false)
    expect(player.queue).toHaveLength(2)
  })

  test('a track without an audio url waits for the download and starts when the url arrives', async () => {
    const player = usePlayerStore()
    player.playQueue([track(1, { audioUrl: undefined })], 0)
    expect(downloadCalls).toHaveLength(1)
    expect(downloadCalls[0].fileId).toBe(1)
    expect(FakeAudio.instances).toHaveLength(0)

    profileAudioUrls[1] = '/tdmedia/?id=1'
    await nextTick()
    expect(FakeAudio.instances).toHaveLength(1)
    expect(player.queue[0].audioUrl).toBe('/tdmedia/?id=1')
    expect(player.queue[0].downloading).toBe(false)
    expect(currentAudio().src).toBe('/tdmedia/?id=1')
    expect(player.isPlaying).toBe(true)
  })

  test('url updates fill queued entries without starting other tracks', async () => {
    const player = usePlayerStore()
    player.playQueue([track(1), track(2, { audioUrl: undefined })], 0)
    profileAudioUrls[2] = '/tdmedia/?id=2'
    await nextTick()
    expect(player.queue[1].audioUrl).toBe('/tdmedia/?id=2')
    expect(player.currentIndex).toBe(0)
    expect(currentAudio().src).toBe('/tdmedia/?id=1')
  })

  test('togglePlay does nothing without a track and pauses/resumes with one', () => {
    const player = usePlayerStore()
    player.togglePlay()
    expect(FakeAudio.instances).toHaveLength(0)

    player.playQueue([track(1)], 0)
    const audio = currentAudio()
    player.togglePlay()
    expect(audio.pauseCalls).toBe(1)
    player.togglePlay()
    expect(audio.playCalls).toBe(2)
    expect(player.isPlaying).toBe(true)
  })

  test('togglePlay on a pending track retries the download', () => {
    const player = usePlayerStore()
    player.playQueue([track(1, { audioUrl: undefined })], 0)
    player.togglePlay()
    expect(downloadCalls).toHaveLength(2)
    expect(FakeAudio.instances).toHaveLength(0)
  })

  test('playNext advances and wraps around', () => {
    const player = usePlayerStore()
    player.playQueue([track(1), track(2)], 0)
    player.playNext()
    expect(player.currentIndex).toBe(1)
    expect(player.currentTrack?.fileId).toBe(2)
    player.playNext()
    expect(player.currentIndex).toBe(0)
    expect(player.currentTrack?.fileId).toBe(1)
  })

  test('playNext from the end respects repeat off, repeat all and repeat one', () => {
    const player = usePlayerStore()
    player.playQueue([track(1)], 0)
    const audio = currentAudio()

    player.repeatMode = 'off'
    player.playNext(true)
    expect(player.currentIndex).toBe(0)
    expect(player.isPlaying).toBe(false)
    expect(player.currentTime).toBe(0)

    player.repeatMode = 'all'
    player.playNext(true)
    expect(player.currentIndex).toBe(0)
    expect(audio.playCalls).toBe(2)

    player.currentTime = 42
    player.repeatMode = 'one'
    player.playNext(true)
    expect(player.currentIndex).toBe(0)
    expect(audio.currentTime).toBe(0)
    expect(player.currentTime).toBe(0)
    expect(audio.playCalls).toBe(3)
  })

  test('playNext with shuffle picks a different track', () => {
    const player = usePlayerStore()
    player.playQueue([track(1), track(2), track(3)], 1)
    player.shuffle = true
    const originalRandom = Math.random
    Math.random = () => 0
    try {
      player.playNext()
    } finally {
      Math.random = originalRandom
    }
    expect(player.currentIndex).toBe(0)
    expect(player.currentTrack?.fileId).toBe(1)
  })

  test('playPrev restarts after 3 seconds or moves to the previous track', () => {
    const player = usePlayerStore()
    player.playQueue([track(1), track(2)], 1)
    const audio = currentAudio()
    const playsBefore = audio.playCalls

    player.currentTime = 5
    player.playPrev()
    expect(player.currentIndex).toBe(1)
    expect(player.currentTime).toBe(0)
    expect(audio.currentTime).toBe(0)
    expect(audio.playCalls).toBe(playsBefore)

    player.currentTime = 1
    player.playPrev()
    expect(player.currentIndex).toBe(0)
    expect(player.currentTrack?.fileId).toBe(1)
    expect(audio.src).toBe('/tdmedia/?id=1')
    expect(audio.playCalls).toBe(playsBefore + 1)
  })

  test('playPrev wraps from the first track to the last', () => {
    const player = usePlayerStore()
    player.playQueue([track(1), track(2)], 0)
    player.playPrev()
    expect(player.currentIndex).toBe(1)
    expect(player.currentTrack?.fileId).toBe(2)
  })

  test('seek clamps the ratio and ignores tracks without duration', () => {
    const player = usePlayerStore()
    player.playQueue([track(1, { duration: 200 })], 0)
    const audio = currentAudio()

    player.seek(0.5)
    expect(audio.currentTime).toBe(100)
    expect(player.currentTime).toBe(100)

    player.seek(2)
    expect(audio.currentTime).toBe(200)
    player.seek(-1)
    expect(audio.currentTime).toBe(0)

    player.queue = [track(2, { duration: 0, audioUrl: '/x' })]
    player.currentIndex = 0
    player.duration = 0
    player.seek(0.5)
    expect(player.currentTime).toBe(0)
  })

  test('progress uses the duration fallback and clamps to 0..1', () => {
    const player = usePlayerStore()
    player.playQueue([track(1, { duration: 50 })], 0)
    player.duration = 0
    player.currentTime = 25
    expect(player.progress).toBe(0.5)
    player.currentTime = 500
    expect(player.progress).toBe(1)
    player.currentTime = -5
    expect(player.progress).toBe(0)
  })

  test('audio events update time, duration and playing state', () => {
    const player = usePlayerStore()
    player.playQueue([track(1, { duration: 10 })], 0)
    const audio = currentAudio()

    audio.currentTime = 4
    audio.emit('timeupdate')
    expect(player.currentTime).toBe(4)

    audio.duration = 120
    audio.emit('loadedmetadata')
    expect(player.duration).toBe(120)

    audio.emit('ended')
    expect(player.currentIndex).toBe(0)
  })

  test('close stops playback and resets the queue', () => {
    const player = usePlayerStore()
    player.playQueue([track(1), track(2)], 0)
    const audio = currentAudio()
    player.close()

    expect(audio.pauseCalls).toBe(1)
    expect(audio.src).toBe('')
    expect(player.queue).toEqual([])
    expect(player.currentIndex).toBe(-1)
    expect(player.currentTrack).toBeNull()
    expect(player.isPlaying).toBe(false)
    expect(player.currentTime).toBe(0)
    expect(player.duration).toBe(0)
  })
})
