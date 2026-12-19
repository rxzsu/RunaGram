import { defineStore } from 'pinia'
import { computed, ref, watch } from 'vue'
import { useTelegramStore, type ProfileAudio } from './telegram'

export const usePlayerStore = defineStore('player', () => {
  const tg = useTelegramStore()

  const queue = ref<ProfileAudio[]>([])
  const currentIndex = ref(-1)
  const isPlaying = ref(false)
  const currentTime = ref(0)
  const duration = ref(0)
  const pendingFileId = ref<number | null>(null)
  const voicePlaybackRate = ref<1 | 1.5 | 2>(1)
  const volume = ref(1)
  const muted = ref(false)
  const shuffle = ref(false)
  const repeatMode = ref<'off' | 'all' | 'one'>('off')

  function cycleVoicePlaybackRate() {
    if (voicePlaybackRate.value === 1) voicePlaybackRate.value = 1.5
    else if (voicePlaybackRate.value === 1.5) voicePlaybackRate.value = 2
    else voicePlaybackRate.value = 1
  }

  function applyAudioVolume() {
    if (!audio) return
    audio.volume = muted.value ? 0 : Math.max(0, Math.min(1, volume.value))
    audio.muted = muted.value
  }

  function setVolume(val: number) {
    volume.value = Math.max(0, Math.min(1, val))
    if (volume.value > 0 && muted.value) muted.value = false
    applyAudioVolume()
  }

  function toggleMute() {
    muted.value = !muted.value
    applyAudioVolume()
  }

  function toggleShuffle() {
    shuffle.value = !shuffle.value
  }

  function cycleRepeat() {
    if (repeatMode.value === 'off') repeatMode.value = 'all'
    else if (repeatMode.value === 'all') repeatMode.value = 'one'
    else repeatMode.value = 'off'
  }

  let audio: HTMLAudioElement | null = null

  const currentTrack = computed<ProfileAudio | null>(() => {
    if (currentIndex.value < 0 || currentIndex.value >= queue.value.length) return null
    return queue.value[currentIndex.value]
  })

  const progress = computed(() => {
    const d = duration.value || currentTrack.value?.duration || 0
    if (d <= 0) return 0
    return Math.max(0, Math.min(1, currentTime.value / d))
  })

  function ensureAudio(): HTMLAudioElement {
    if (!audio) {
      audio = new Audio()
      applyAudioVolume()
      audio.addEventListener('timeupdate', () => {
        if (audio) currentTime.value = audio.currentTime || 0
      })
      audio.addEventListener('loadedmetadata', () => {
        if (audio && Number.isFinite(audio.duration) && audio.duration > 0) {
          duration.value = audio.duration
        }
      })
      audio.addEventListener('ended', () => {
        playNext(true)
      })
      audio.addEventListener('play', () => {
        isPlaying.value = true
      })
      audio.addEventListener('pause', () => {
        isPlaying.value = false
      })
    }
    return audio
  }

  function startTrack(track: ProfileAudio) {
    if (!track.audioUrl) {
      pendingFileId.value = track.fileId
      tg.downloadProfileAudio(track)
      return
    }
    const el = ensureAudio()
    applyAudioVolume()
    if (el.src !== new URL(track.audioUrl, window.location.origin).href) {
      el.src = track.audioUrl
      currentTime.value = 0
      duration.value = track.duration || 0
    }
    pendingFileId.value = null
    void el.play().catch(() => {
      isPlaying.value = false
    })
  }

  function playQueue(tracks: ProfileAudio[], index: number) {
    if (!tracks.length || index < 0 || index >= tracks.length) return
    const clicked = tracks[index]
    if (currentTrack.value?.fileId === clicked.fileId) {
      togglePlay()
      return
    }
    queue.value = tracks.map((t) => ({ ...t }))
    currentIndex.value = index
    startTrack(queue.value[index])
  }

  function togglePlay() {
    const track = currentTrack.value
    if (!track) return
    if (!track.audioUrl) {
      startTrack(track)
      return
    }
    const el = ensureAudio()
    if (el.paused) {
      void el.play().catch(() => {
        isPlaying.value = false
      })
    } else {
      el.pause()
    }
  }

  function playNext(fromEnded = false) {
    if (queue.value.length === 0) return
    if (fromEnded && repeatMode.value === 'one') {
      const el = ensureAudio()
      el.currentTime = 0
      currentTime.value = 0
      void el.play().catch(() => {
        isPlaying.value = false
      })
      return
    }
    if (shuffle.value && queue.value.length > 1) {
      let nextIdx = currentIndex.value
      while (nextIdx === currentIndex.value) {
        nextIdx = Math.floor(Math.random() * queue.value.length)
      }
      currentIndex.value = nextIdx
    } else {
      const isLast = currentIndex.value >= queue.value.length - 1
      if (fromEnded && isLast && repeatMode.value === 'off') {
        isPlaying.value = false
        currentTime.value = 0
        return
      }
      currentIndex.value = (currentIndex.value + 1) % queue.value.length
    }
    currentTime.value = 0
    const next = queue.value[currentIndex.value]
    duration.value = next.duration || 0
    startTrack(next)
  }

  // If the track has been playing for 3+ seconds, restart it; otherwise go to the previous track.
  function playPrev() {
    if (queue.value.length === 0) return
    const el = ensureAudio()
    if (currentTime.value >= 3 || el.currentTime >= 3) {
      el.currentTime = 0
      currentTime.value = 0
      if (el.paused && currentTrack.value?.audioUrl) {
        void el.play().catch(() => {
          isPlaying.value = false
        })
      }
      return
    }
    const prevIdx = (currentIndex.value - 1 + queue.value.length) % queue.value.length
    currentIndex.value = prevIdx
    currentTime.value = 0
    const prev = queue.value[prevIdx]
    duration.value = prev.duration || 0
    startTrack(prev)
  }

  function seek(ratio: number) {
    const clamped = Math.max(0, Math.min(1, ratio))
    const d = duration.value || currentTrack.value?.duration || 0
    if (d <= 0) return
    const el = ensureAudio()
    el.currentTime = clamped * d
    currentTime.value = el.currentTime
  }

  function close() {
    if (audio) {
      audio.pause()
      audio.src = ''
    }
    queue.value = []
    currentIndex.value = -1
    isPlaying.value = false
    currentTime.value = 0
    duration.value = 0
    pendingFileId.value = null
  }

  watch(
    () => tg.profileAudioUrls,
    (urls) => {
      for (const entry of queue.value) {
        const url = urls[entry.fileId]
        if (url && !entry.audioUrl) {
          entry.audioUrl = url
          entry.downloading = false
        }
      }
      const waitId = pendingFileId.value
      if (waitId && urls[waitId]) {
        const ready = queue.value.find((q) => q.fileId === waitId)
        if (ready && currentTrack.value?.fileId === waitId) {
          startTrack(ready)
        }
      }
    },
    { deep: true }
  )

  return {
    queue,
    currentIndex,
    currentTrack,
    isPlaying,
    currentTime,
    duration,
    progress,
    voicePlaybackRate,
    volume,
    muted,
    shuffle,
    repeatMode,
    cycleVoicePlaybackRate,
    setVolume,
    toggleMute,
    toggleShuffle,
    cycleRepeat,
    playQueue,
    togglePlay,
    playNext,
    playPrev,
    seek,
    close,
  }
})
