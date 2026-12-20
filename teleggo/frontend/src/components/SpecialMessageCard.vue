<script setup lang="ts">
import { computed } from 'vue'
import { useTelegramStore, type MessageItem } from '../stores/telegram'
import { renderEmojiText } from '../utils/emoji'

const props = defineProps<{ msg: MessageItem }>()
const tg = useTelegramStore()

const amount = computed(() => {
  const inv = props.msg.invoice
  if (!inv) return ''
  const value = inv.currency === 'XTR' ? inv.amount : inv.amount / 100
  const label = inv.currency === 'XTR' ? '⭐' : inv.currency
  return `${value.toLocaleString('ru-RU')} ${label}`
})

const callLabel = computed(() => {
  const call = props.msg.call
  if (!call) return ''
  if (call.isMissed) return 'Пропущенный звонок'
  const minutes = Math.floor(call.duration / 60)
  const seconds = String(call.duration % 60).padStart(2, '0')
  return `${call.isVideo ? 'Видеозвонок' : 'Звонок'} · ${minutes}:${seconds}`
})

function vote(optionId: number) {
  if (!props.msg.poll || props.msg.poll.isClosed) return
  void tg.votePoll(props.msg.chatId, props.msg.id, props.msg.poll.id, optionId)
}
</script>

<template>
  <div class="w-full min-w-0 max-w-[320px] space-y-2 rounded-[18px] bg-white/[0.06] p-3 text-[12.5px] text-white/90">
    <!-- Poll / quiz -->
    <template v-if="msg.poll">
      <div class="flex items-center gap-1.5 font-semibold text-white">
        <span>📊</span>
        <span class="min-w-0 flex-1" v-html="renderEmojiText(msg.poll.question)" />
        <span v-if="msg.poll.isClosed" class="rounded-full bg-white/10 px-1.5 py-0.5 text-[10px] font-medium text-white/55">закрыт</span>
      </div>
      <div class="space-y-1.5">
        <button
          v-for="option in msg.poll.options"
          :key="option.id"
          type="button"
          :disabled="msg.poll.isClosed"
          @click="vote(option.id)"
          :class="[
            'relative flex w-full items-center gap-2 overflow-hidden rounded-xl border px-2.5 py-1.5 text-left transition',
            option.isChosen
              ? 'border-[#0a84ff]/60 bg-[#0a84ff]/15 text-white'
              : 'border-white/[0.07] bg-white/[0.03] hover:bg-white/[0.08]',
          ]"
        >
          <span
            v-if="msg.poll.canSeeResults"
            class="absolute inset-y-0 left-0 bg-[#0a84ff]/20"
            :style="{ width: `${option.votePercentage}%` }"
          />
          <span class="relative flex min-w-0 flex-1 items-center gap-1.5">
            <span
              :class="[
                'flex h-3.5 w-3.5 shrink-0 items-center justify-center rounded-full border',
                option.isChosen ? 'border-[#0a84ff] bg-[#0a84ff]' : 'border-white/35',
              ]"
            >
              <span v-if="option.isChosen" class="h-1.5 w-1.5 rounded-full bg-white" />
            </span>
            <span class="min-w-0 flex-1 truncate" v-html="renderEmojiText(option.text)" />
          </span>
          <span v-if="msg.poll.canSeeResults" class="relative shrink-0 tabular-nums text-[11px] text-white/55">
            {{ Math.round(option.votePercentage) }}%
          </span>
        </button>
      </div>
      <div class="flex items-center justify-between text-[10.5px] text-white/45">
        <span>{{ msg.poll.totalVoterCount }} голос(ов)</span>
        <span v-if="msg.poll.isQuiz">викторина</span>
      </div>
      <p v-if="msg.poll.explanation" class="text-[11.5px] text-white/65" v-html="renderEmojiText(msg.poll.explanation)" />
    </template>

    <!-- Location / venue -->
    <template v-else-if="msg.location">
      <div class="relative flex h-24 items-center justify-center overflow-hidden rounded-[14px] bg-gradient-to-br from-[#123d55] to-[#1b2a3a]">
        <div class="absolute inset-0 opacity-35" style="background-image: linear-gradient(rgba(255,255,255,.08) 1px, transparent 1px), linear-gradient(90deg, rgba(255,255,255,.08) 1px, transparent 1px); background-size: 24px 24px" />
        <svg class="relative h-8 w-8 drop-shadow" viewBox="0 0 24 24" fill="#ff453a">
          <path d="M12 2a7 7 0 00-7 7c0 5 7 13 7 13s7-8 7-13a7 7 0 00-7-7zm0 9.5A2.5 2.5 0 1112 6a2.5 2.5 0 010 5.5z" />
        </svg>
      </div>
      <div v-if="msg.location.title" class="font-medium text-white">{{ msg.location.title }}</div>
      <div v-if="msg.location.address" class="text-[11px] text-white/50">{{ msg.location.address }}</div>
      <div class="text-[10.5px] tabular-nums text-white/40">
        {{ msg.location.latitude.toFixed(5) }}, {{ msg.location.longitude.toFixed(5) }}
      </div>
    </template>

    <!-- Contact -->
    <template v-else-if="msg.contact">
      <div class="flex items-center gap-2.5">
        <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-full bg-[#0a84ff]/25 text-sm font-semibold text-[#64d2ff]">
          {{ msg.contact.name.slice(0, 1).toUpperCase() }}
        </div>
        <div class="min-w-0 flex-1">
          <div class="truncate font-medium text-white">{{ msg.contact.name }}</div>
          <div class="truncate text-[11px] text-white/50">{{ msg.contact.phoneNumber }}</div>
        </div>
      </div>
      <button
        v-if="msg.contact.userId"
        type="button"
        class="w-full rounded-xl bg-[#0a84ff]/20 py-1.5 text-[11.5px] font-medium text-[#64d2ff] transition hover:bg-[#0a84ff]/30"
        @click="tg.openUserProfile(msg.contact!.userId!)"
      >
        Открыть профиль
      </button>
    </template>

    <!-- Invoice -->
    <template v-else-if="msg.invoice">
      <div class="text-[11px] uppercase tracking-wide text-white/45">Счёт</div>
      <div class="font-semibold text-white">{{ msg.invoice.title }}</div>
      <div v-if="msg.invoice.description" class="text-[11.5px] text-white/55">{{ msg.invoice.description }}</div>
      <div class="pt-0.5 text-[15px] font-semibold text-[#64d2ff]">{{ amount }}</div>
    </template>

    <!-- Game -->
    <template v-else-if="msg.game">
      <div class="flex items-center gap-2 font-semibold text-white">
        <span>🎮</span>{{ msg.game.title }}
      </div>
      <div v-if="msg.game.description" class="whitespace-pre-wrap text-[11.5px] text-white/55" v-html="renderEmojiText(msg.game.description)" />
    </template>

    <!-- Call -->
    <template v-else-if="msg.call">
      <div class="flex items-center gap-2">
        <span :class="['flex h-9 w-9 items-center justify-center rounded-full', msg.call.isMissed ? 'bg-[#ff453a]/20 text-[#ff6b62]' : 'bg-[#0a84ff]/20 text-[#64d2ff]']">
          <svg class="h-4 w-4" viewBox="0 0 24 24" fill="currentColor">
            <path d="M6.6 10.8a15 15 0 006.6 6.6l2.2-2.2a1 1 0 011-.24c1.1.37 2.3.57 3.6.57a1 1 0 011 1V20a1 1 0 01-1 1A17 17 0 013 4a1 1 0 011-1h3.5a1 1 0 011 1c0 1.3.2 2.5.57 3.6a1 1 0 01-.24 1l-2.23 2.2z" />
          </svg>
        </span>
        <span :class="msg.call.isMissed ? 'text-[#ff6b62]' : 'text-white'">{{ callLabel }}</span>
      </div>
    </template>
  </div>
</template>
