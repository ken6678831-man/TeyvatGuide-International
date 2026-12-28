<!-- 原神国际服 · 亚洲服务器 -->
<template>
  <div class="asia" :aria-busy="busy">
    <header>
      <div class="line">
        <img alt="" src="/UI/nav/paimon.webp" width="42" />
        <h1>TG International</h1>
      </div>
      <RouterLink to="/home">原版首页 <v-icon icon="mdi-arrow-right" size="18" /></RouterLink>
    </header>
    <section class="hero">
      <div class="region"><v-icon icon="mdi-earth" size="18" /> 原神国际服 · Asia</div>
      <template v-if="active && !adding">
        <h2>
          {{ active.nickname }} <small>冒险等阶 {{ active.level }}</small>
        </h2>
        <div class="line">
          <select
            v-if="roles.length > 1"
            aria-label="亚服角色"
            :disabled="busy"
            :value="currentUid"
            @change="switchRole"
          >
            <option v-for="r in roles" :key="r.uid" :value="r.uid">
              {{ r.nickname }} · {{ maskUidTail(r.uid) }}
            </option>
          </select>
          <span v-else>UID {{ maskUid(currentUid) }}</span>
          <button class="primary" type="button" :disabled="busy" @click="run(syncAll)">
            <v-icon icon="mdi-sync" size="18" /> 同步亚服数据
          </button>
          <button type="button" :disabled="busy" @click="adding = true">添加亚服账号</button>
          <button type="button" :disabled="busy" @click="run(disconnect)">退出当前账号</button>
        </div>
        <div class="line daily">
          <button type="button" :disabled="busy" @click="run(() => checkin())">一键签到</button>
          <label class="remember" title="需要保持登录，启动时为当前 HoYoLAB 账号签到">
            <input v-model="autoCheckin" type="checkbox" :disabled="busy" @change="toggleCheckin" />
            启动时自动签到
          </label>
          <span role="status">{{ checkinResult }}</span>
        </div>
      </template>
      <template v-else>
        <h2>连接 HoYoLAB</h2>
        <p>
          {{
            pending
              ? "在新窗口完成登录，保持窗口打开，回到这里确认。"
              : "登录后同步亚服数据。无需国服 SToken。取消保持登录后，仅在本次运行期间使用凭据。"
          }}
        </p>
        <div class="line">
          <button
            v-if="pending"
            type="button"
            class="primary"
            :disabled="busy"
            @click="run(() => connect())"
          >
            已登录，读取亚服角色
          </button>
          <button type="button" :class="{ primary: !pending }" :disabled="busy" @click="run(begin)">
            {{ pending ? "回到登录窗口" : "HoYoLAB 网页登录" }}
            <v-icon icon="mdi-open-in-new" size="17" />
          </button>
          <button type="button" :disabled="busy" :aria-expanded="manual" @click="manual = !manual">
            {{ manual ? "收起" : "使用 Cookie 登录" }}
          </button>
          <label class="remember"
            ><input v-model="remember" type="checkbox" :disabled="busy" /> 保持登录（macOS
            钥匙串）</label
          >
          <button v-if="pending || adding" type="button" :disabled="busy" @click="run(cancelAdd)">
            取消
          </button>
        </div>
        <form
          v-if="manual"
          class="line"
          autocomplete="off"
          @submit.prevent="submitSecret($event, false)"
        >
          <input
            type="password"
            required
            aria-label="HoYoLAB Cookie"
            placeholder="粘贴 HoYoLAB Cookie"
            autocomplete="off"
            :disabled="busy"
          />
          <button class="primary" :disabled="busy" type="submit">验证 Cookie</button>
        </form>
      </template>
    </section>
    <div role="status" class="status">
      <v-progress-circular v-if="busy" indeterminate size="16" width="2" />
      <span v-if="error" class="failure">{{ error }}</span>
      <span v-else-if="progress">{{ progress }}</span>
      <span v-else>{{
        active ? "同步后的角色、战绩与祈愿记录保存在本机。" : "未登录也可以查看本机已保存的记录。"
      }}</span>
    </div>
    <AsiaGift v-if="active && !adding" :key="active.uid" :role="active" :disabled="busy" />
    <div class="panels">
      <section v-for="card in panels" :key="card.id" class="panel">
        <header>
          <div class="line">
            <img :src="card.icon" alt="" height="36" width="36" />
            <h2>{{ card.title }}</h2>
          </div>
          <button
            v-if="active && !adding"
            type="button"
            :disabled="busy"
            @click="run(() => update(card))"
          >
            <v-icon icon="mdi-refresh" size="16" /> 同步
          </button>
        </header>
        <p v-if="failures[card.id]" class="failure">{{ failures[card.id] }}</p>
        <template v-if="card.id === 'note'">
          <dl>
            <div>
              <dt>原粹树脂</dt>
              <dd>{{ note ? note.current_resin + " / " + note.max_resin : "—" }}</dd>
            </div>
            <div>
              <dt>每日委托</dt>
              <dd>{{ note ? note.finished_task_num + " / " + note.total_task_num : "—" }}</dd>
            </div>
            <div>
              <dt>洞天宝钱</dt>
              <dd>{{ note?.current_home_coin ?? "—" }}</dd>
            </div>
            <div>
              <dt>探索派遣</dt>
              <dd>
                {{ note ? note.current_expedition_num + " / " + note.max_expedition_num : "—" }}
              </dd>
            </div>
          </dl>
          <p v-if="note">{{ recovery }} · 周本减半剩余 {{ note.remain_resin_discount_num }} 次</p>
          <p v-else>请在 HoYoLAB 开启实时便笺。</p>
        </template>
        <template v-else-if="card.id === 'record'">
          <dl>
            <div>
              <dt>活跃天数</dt>
              <dd>{{ record?.stats.active_day_number ?? "—" }}</dd>
            </div>
            <div>
              <dt>成就</dt>
              <dd>{{ record?.stats.achievement_number ?? "—" }}</dd>
            </div>
            <div>
              <dt>角色</dt>
              <dd>{{ record?.stats.avatar_number ?? "—" }}</dd>
            </div>
            <div>
              <dt>深境螺旋</dt>
              <dd>{{ record?.stats.spiral_abyss || "—" }}</dd>
            </div>
          </dl>
          <RouterLink to="/user/record">查看完整战绩与探索度 →</RouterLink>
        </template>
        <template v-else-if="card.id === 'characters'">
          <p v-if="characters.length">
            {{ characters.length }} 名角色 · 已装备 {{ weapons }} 件武器、{{ artifacts }} 件圣遗物
          </p>
          <p v-else>同步角色、已装备的武器与圣遗物。</p>
          <p>不含背包库存，养成计划采用本地计算。</p>
          <div class="line">
            <RouterLink to="/user/characters">角色详情 →</RouterLink>
            <RouterLink to="/user/cultivation">养成计划 →</RouterLink>
          </div>
        </template>
        <template v-else>
          <p>{{ wishes ?? "单独同步官方可查询的祈愿记录，也可从本地导入 UIGF 文件。" }}</p>
          <div class="line">
            <RouterLink to="/user/gacha">祈愿统计与导入 →</RouterLink>
            <CopyWishLink v-if="active && !adding" :uid="currentUid" :disabled="busy" />
            <button
              v-if="active && !adding"
              :disabled="busy"
              type="button"
              :aria-expanded="useLink"
              @click="useLink = !useLink"
            >
              {{ useLink ? "收起" : "使用祈愿链接" }}
            </button>
          </div>
          <form
            v-if="active && !adding && useLink"
            autocomplete="off"
            class="line"
            @submit.prevent="submitSecret($event, true)"
          >
            <input
              type="password"
              required
              autocomplete="off"
              aria-label="官方祈愿记录链接"
              placeholder="粘贴游戏内官方祈愿记录链接"
              :disabled="busy"
            />
            <button type="submit" :disabled="busy">读取记录</button>
          </form>
        </template>
        <small v-if="times[card.id]" class="timestamp">上次同步 {{ times[card.id] }}</small>
      </section>
    </div>
    <section class="panel challenges">
      <header>
        <h2>高难挑战</h2>
        <button
          v-if="active && !adding"
          type="button"
          :disabled="busy"
          @click="run(updateChallenges)"
        >
          同步高难战绩
        </button>
      </header>
      <div class="line">
        <RouterLink to="/user/abyss">深境螺旋 →</RouterLink>
        <RouterLink to="/user/combat">幻想真境剧诗 →</RouterLink>
        <RouterLink to="/user/challenge">幽境危战 →</RouterLink>
      </div>
      <p v-if="challengeStatus">{{ challengeStatus }}</p>
    </section>
    <footer>
      国际服适配测试版 · 高难战绩取决于 HoYoLAB 开放的数据及隐私设置，首次同步请核对各期记录。
    </footer>
  </div>
</template>
<script lang="ts" setup>
import AsiaGift from "@comp/app/asia-gift.vue";
import showDialog from "@comp/func/dialog.js";
import CopyWishLink from "@comp/userGacha/copy-wish-link.vue";
import useUserStore from "@store/user.js";
import { maskUid, maskUidTail } from "@utils/display/TGUid.js";
import { computed, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";

import {
  cancelLogin,
  checkin,
  autoCheckin,
  loadPreference,
  toggleCheckin,
  checkinResult,
  roles,
  currentUid,
  login,
  openLogin,
  logout,
  restore,
  selectRole,
  syncRecord,
  syncCharacters,
  syncNote,
  syncWishes,
  note,
  record,
  characters,
} from "@/request/asia.js";

const route = useRoute();
const router = useRouter();
const adding = ref(route.query.add === "asia");
watch(
  () => route.query.add,
  (v) => {
    adding.value = v === "asia";
  },
);
const panels = <const>[
  { id: "note", title: "实时便笺", icon: "/UI/daily/resin.webp", sync: syncNote },
  { id: "record", title: "原神战绩", icon: "/UI/nav/userRecord.webp", sync: syncRecord },
  { id: "characters", title: "角色与装备", icon: "/UI/nav/userAvatar.webp", sync: syncCharacters },
  { id: "wishes", title: "祈愿记录", icon: "/UI/nav/userGacha.webp", sync: syncWishes },
];
const active = computed(() => roles.value.find((role) => role.uid === currentUid.value));
const weapons = computed<number>(() => characters.value.filter((entry) => entry.weapon?.id).length);
const artifacts = computed<number>(() =>
  characters.value.reduce((sum, entry) => sum + entry.relics.length, 0),
);
const recovery = computed<string>(() => {
  const minutes = Math.ceil(Number(note.value?.resin_recovery_time) / 60);
  if (!Number.isFinite(minutes)) return "树脂恢复时间未知";
  return minutes > 0
    ? `同步时距回满约 ${Math.floor(minutes / 60)} 小时 ${minutes % 60} 分钟`
    : "树脂已满";
});

const remember = ref<boolean>(true);
const challengeStatus = ref<string>("");
const pending = ref<boolean>(false);
const busy = ref<boolean>(false);
const manual = ref<boolean>(false);
const useLink = ref<boolean>(false);
const progress = ref<string>("");
const error = ref<string>("");
const failures = ref<Record<string, string>>({});
const times = ref<Record<string, string>>({});
const wishes = ref<string>();

function explain(reason: unknown): string {
  return reason instanceof Error ? reason.message : "操作未完成，请重试。";
}

async function run(action: () => Promise<void>): Promise<void> {
  if (busy.value) return;
  busy.value = true;
  error.value = "";
  try {
    await action();
  } catch (reason) {
    error.value = explain(reason);
  } finally {
    progress.value = "";
    busy.value = false;
  }
}

function reset(): void {
  challengeStatus.value = "";
  pending.value = false;
  manual.value = false;
  useLink.value = false;
  failures.value = {};
  times.value = {};
  wishes.value = undefined;
}

async function begin(): Promise<void> {
  await openLogin();
  pending.value = true;
  manual.value = false;
}

async function cancelAdd(): Promise<void> {
  await cancelLogin();
  pending.value = false;
  manual.value = false;
  adding.value = false;
  if (route.query.add)
    await router.replace(useUserStore().account.gameBiz === "hk4e_cn" ? "/home" : "/");
}
async function disconnect(): Promise<void> {
  if (
    !(await showDialog.check(
      "退出当前 HoYoLAB 账号",
      "仅清除此账号的登录信息，保留本机角色、战绩及祈愿数据。",
    ))
  )
    return;
  await logout();
  reset();
}

async function connect(cookie?: string): Promise<void> {
  progress.value = "正在读取亚服角色…";
  await login(cookie, remember.value);
  adding.value = false;
  if (route.query.add) await router.replace("/");
  loadPreference();
  reset();
  await syncAll();
}

function submitSecret(event: Event, isLink: boolean): void {
  if (busy.value || !(event.currentTarget instanceof HTMLFormElement)) return;
  const input = event.currentTarget.querySelector("input");
  if (!input) return;
  const secret = input.value.trim();
  input.value = "";
  if (!secret) return;
  if (isLink) void run(() => update(panels[3], secret));
  else void run(() => connect(secret));
}

function switchRole(event: Event): void {
  if (!(event.target instanceof HTMLSelectElement)) return;
  const uid = event.target.value;
  void run(async () => {
    await selectRole(uid);
    loadPreference();
    reset();
    await syncAll();
  });
}

async function update(card: (typeof panels)[number], link?: string, stage = ""): Promise<void> {
  progress.value = `${stage}正在同步${card.title}…`;
  failures.value[card.id] = "";
  try {
    if (card.id === "wishes") {
      const count = await card.sync(link);
      wishes.value = `本次新增 ${count} 条祈愿记录。`;
      useLink.value = false;
    } else await card.sync();
    times.value[card.id] = new Date().toLocaleTimeString("zh-CN", { hour12: false });
  } catch (reason) {
    failures.value[card.id] = explain(reason);
  }
}

async function updateChallenges(): Promise<void> {
  progress.value = "正在同步深境螺旋、幻想真境剧诗与幽境危战…";
  challengeStatus.value = "";
  const { syncChallenges } = await import("@req/asiaChallenge.js");
  challengeStatus.value = await syncChallenges(currentUid.value);
}

async function syncAll(): Promise<void> {
  const owner = currentUid.value;
  for (const [index, card] of panels.slice(0, 3).entries()) {
    if (!owner || currentUid.value !== owner) return;
    await update(card, undefined, `${index + 1} / 4 · `);
  }
  if (currentUid.value === owner) await updateChallenges();
}

onMounted(() =>
  run(async () => {
    if (useUserStore().account.gameBiz === "hk4e_cn") {
      if (!adding.value && route.query.view !== "asia") await router.replace("/home");
      return;
    }
    progress.value = "正在检查登录状态…";
    await restore();
    loadPreference();
    if (!adding.value) await checkin(true);
    if (active.value && !record.value) await syncAll();
  }),
);
</script>
<style lang="scss" scoped>
.asia {
  max-width: 1320px;
  padding: 10px 20px 28px;
  margin: 0 auto;
  font-size: 15px;
}

header,
.line,
.status,
.region {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 12px;
}

header {
  justify-content: space-between;
}

h1,
h2,
dd,
.primary {
  color: var(--common-text-title);
  font-family: var(--font-title);
  font-weight: normal;
}

h1 {
  font-size: 24px;
}

h2 {
  font-size: 20px;
}

a {
  color: var(--box-text-4);
  text-decoration: none;
}

a:hover {
  text-decoration: underline;
}

button,
select,
input {
  padding: 8px 15px;
  border: 1px solid var(--common-shadow-2);
  border-radius: 9px;
  color: inherit;
  font: inherit;
}

button,
select {
  cursor: pointer;
}

button:disabled,
select:disabled {
  cursor: default;
  opacity: 0.58;
}

form {
  max-width: 580px;
  margin-top: 12px;
}

input {
  min-width: 180px;
  max-width: 100%;
  flex: 1;
  background: var(--app-page-bg);
}

input::placeholder {
  color: inherit;
  opacity: 0.74;
}

.daily {
  margin-top: 12px;
}

.challenges {
  margin-top: 18px;
}

.remember input {
  width: 16px;
  min-width: 0;
  height: 16px;
  appearance: auto;
  vertical-align: middle;
}

.hero {
  padding: 30px 36px;
  border-radius: 18px;
  margin-top: 20px;
  background:
    linear-gradient(100deg, #142646ff 0%, #183968e6 40%, #1d538017 86%),
    url("/WIKI/nameCard/bg/纪行·熄星.webp") right center/auto 100% no-repeat,
    #345f90ff;
  color: var(--tgc-white-1);

  .region {
    color: var(--tgc-yellow-2);
    gap: 8px;
  }

  h2 {
    margin: 10px 0;
    color: inherit;
    font-size: 30px;
    overflow-wrap: anywhere;
  }

  p {
    margin-bottom: 20px;
  }

  small {
    font-size: 16px;
  }

  button,
  select,
  input {
    border: 1px solid #ffffff77;
    background: #0e2443ad;
    color: inherit;
  }

  .primary {
    border-color: transparent;
    background: var(--tgc-yellow-2);
    color: #192b49ff;
  }
}

button:enabled:hover {
  box-shadow: inset 0 0 0 1px currentcolor;
}

.status,
footer,
.timestamp {
  color: var(--box-text-4);
  font-size: 14px;
}

.status {
  padding: 14px 4px;
}

footer {
  margin-top: 16px;
  text-align: center;
}

.panels {
  display: grid;
  gap: 18px;
  grid-template-columns: repeat(auto-fit, minmax(min(460px, 100%), 1fr));
}

.panel {
  display: flex;
  flex-direction: column;
  padding: 20px 24px;
  border: 1px solid var(--common-shadow-1);
  border-radius: 16px;
  background: var(--box-bg-1);
  color: var(--box-text-1);
  gap: 14px;
  overflow-wrap: anywhere;
}

dl {
  display: grid;
  gap: 10px;
  grid-template-columns: repeat(4, 1fr);
}

dt {
  color: var(--box-text-4);
  font-size: 14px;
}

dd {
  font-size: 21px;
}

.failure {
  color: var(--tgc-red-1);
}

@media (width<=650px) {
  .asia {
    padding-inline: 4px;
  }

  .hero,
  .panel {
    padding: 18px;
  }

  dl {
    grid-template-columns: repeat(2, 1fr);
  }
}
</style>
