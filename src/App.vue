<!--主界面 -->
<template>
  <v-app v-model:theme="vuetifyTheme">
    <TSidebar v-if="isMain" />
    <v-main class="app-main">
      <v-container :fluid="true" class="app-container">
        <div class="app-page-content">
          <router-view v-slot="{ Component }">
            <component :is="Component" v-if="Component" :key="userStore.accountRevision" />
            <div v-else class="app-route-loading" role="status">
              <v-progress-circular indeterminate />
              <span>正在加载页面…</span>
            </div>
          </router-view>
        </div>
      </v-container>
    </v-main>
    <TBackTop />
  </v-app>
</template>
<script lang="ts" setup>
import TBackTop from "@comp/app/t-backTop.vue";
import TSidebar from "@comp/app/t-sidebar.vue";
import showDialog from "@comp/func/dialog.js";
import showLoading from "@comp/func/loading.js";
import showSnackbar from "@comp/func/snackbar.js";
import gameEnum from "@enum/game.js";
import OtherApi from "@req/otherReq.js";
import TGSqlite from "@Sql/index.js";
import TSUserAccount from "@Sqlm/userAccount.js";
import TSUserAchi from "@Sqlm/userAchi.js";
import TSUserBagAvatar from "@Sqlm/userBagAvatar.js";
import TSUserBagMaterial from "@Sqlm/userBagMaterial.js";
import TSUserBagRelic from "@Sqlm/userBagRelic.js";
import TSUserBagWeapon from "@Sqlm/userBagWeapon.js";
import useAppStore from "@store/app.js";
import useGameLauncherStore from "@store/gameLauncher.js";
import useUserStore from "@store/user.js";
import { app, core, event, webviewWindow } from "@tauri-apps/api";
import type { Event, UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { type CliMatches, getMatches } from "@tauri-apps/plugin-cli";
import { openUrl } from "@tauri-apps/plugin-opener";
import { resizeWindow, setWindowPos } from "@utils/app/TGWindow.js";
import { maskUid } from "@utils/display/TGUid.js";
import { launchInstallation, migrateLegacyGameInstallation } from "@utils/game/TGGame.js";
import { listGameInstallations } from "@utils/game/TGGameLauncher.js";
import TGLogger from "@utils/system/TGLogger.js";
import { storeToRefs } from "pinia";
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import { useRouter } from "vue-router";
import { useTheme } from "vuetify";

const router = useRouter();
const appStore = useAppStore();
const gameLauncherStore = useGameLauncherStore();
const {
  theme,
  needResize,
  deviceInfo,
  isLogin,
  userDir,
  gameDir,
  buildTime,
  autoUpdateDatabase,
  closeToTray,
  useProxy,
} = storeToRefs(appStore);
const userStore = useUserStore();
const { uid, briefInfo, account, cookie } = storeToRefs(userStore);

const isMain = ref<boolean>(false);
const vuetifyTheme = computed<string>(() => (theme.value === "dark" ? "dark" : "light"));
const vuetifyThemeApi = useTheme();

watch(
  vuetifyTheme,
  (value) => {
    void vuetifyThemeApi.change(value);
  },
  { immediate: true },
);

let themeListener: UnlistenFn | null = null;
let dpListener: UnlistenFn | null = null;
let resizeListener: UnlistenFn | null = null;
let yaeListener: UnlistenFn | null = null;
let closeListener: UnlistenFn | null = null;
let trayLaunchListener: UnlistenFn | null = null;
let textScaleListener: UnlistenFn | null = null;
let yaeFlag: Array<string> = [];

onMounted(async () => {
  const win = getCurrentWindow();
  isMain.value = win.label === "TeyvatGuide";
  try {
    await appStore.initializePaths();
  } catch (error) {
    showSnackbar.error(`读取应用目录失败：${error}`);
  }
  if (isMain.value) {
    await core.invoke("game_http_proxy_configure", { useSystemProxy: useProxy.value });
    const title = "TG International v" + (await app.getVersion()) + " Beta";
    await win.setTitle(title);
    await listenOnInit();
    dpListener = await event.listen<string>("active_deep_link", handleDpListen);
    yaeListener = await event.listen<TGApp.Plugins.Yae.RsEvent>("yae_read", handleYaeListen);
    closeListener = await event.listen("main-window-close-requested", handleWindowClose);
    trayLaunchListener = await event.listen("tray://launch-game", handleTrayLaunch);
    await nextTick();
    await core.invoke("init_app");
  }
  if (needResize.value !== "false") await resizeWindow();
  document.documentElement.className = theme.value;
  themeListener = await event.listen<string>("readTheme", handleThemeListen);
  resizeListener = await event.listen<string>("needResize", handleResizeListen);
  textScaleListener = await event.listen<void>("text_scale_change", resizeWindow);
  const isShow = await win.isVisible();
  if (!isShow) {
    if (needResize.value === "false") {
      await setWindowPos();
    } else {
      await win.center();
    }
    await win.show();
  }
});

onUnmounted(() => {
  if (dpListener !== null) {
    dpListener();
    dpListener = null;
  }
  if (yaeListener !== null) {
    yaeListener();
    yaeListener = null;
  }
  if (themeListener !== null) {
    themeListener();
    themeListener = null;
  }
  if (resizeListener !== null) {
    resizeListener();
    resizeListener = null;
  }
  if (closeListener !== null) {
    closeListener();
    closeListener = null;
  }
  if (trayLaunchListener !== null) {
    trayLaunchListener();
    trayLaunchListener = null;
  }
  if (textScaleListener !== null) {
    textScaleListener();
    textScaleListener = null;
  }
});

async function revealMainWindow(): Promise<void> {
  const window = getCurrentWindow();
  if (await window.isMinimized()) await window.unminimize();
  if (!(await window.isVisible())) await window.show();
  await window.setFocus();
}

async function handleTrayLaunch(): Promise<void> {
  let installations: Array<TGApp.Game.Installation.Item>;
  try {
    installations = await listGameInstallations();
  } catch (error) {
    showSnackbar.error(`读取游戏安装失败：${error}`);
    await revealMainWindow();
    return;
  }
  const installation = installations.find((item) => item.isChosen) ?? installations[0];
  if (installation === undefined) {
    showSnackbar.warn("请先在游戏安装页面登记游戏安装");
    await revealMainWindow();
    return;
  }
  const needsSchemeSwitch =
    installation.schemeId === gameEnum.installation.scheme.CN_OFFICIAL &&
    isLogin.value &&
    account.value.isOfficial !== 1;
  if (needsSchemeSwitch) {
    gameLauncherStore.requestLaunch();
    if (router.currentRoute.value.path !== "/game") await router.push("/game");
    await revealMainWindow();
    return;
  }
  const launched = isLogin.value
    ? await launchInstallation(installation, account.value, cookie.value)
    : await launchInstallation(installation);
  if (!launched) {
    await revealMainWindow();
  }
}

/**
 * 自定义URL协议监听处理
 * @param {Event<string>} event - 事件
 * @returns {Promise<void>}
 */
async function handleDpListen(event: Event<string>): Promise<void> {
  const windowGet = new webviewWindow.WebviewWindow("TeyvatGuide");
  if (await windowGet.isMinimized()) await windowGet.unminimize();
  if (!(await windowGet.isVisible())) await windowGet.show();
  await windowGet.setFocus();
  const payload = await parseDeepLink(event.payload);
  if (payload === false) {
    showSnackbar.error("无效的 deep link！", 3000);
    return;
  }
  await handleDeepLink(payload);
}

/**
 * Yae监听处理
 * @param {Event<TGApp.Plugins.Yae.RsEvent>} event
 * @returns {Promise<void>}
 */
async function handleYaeListen(event: Event<TGApp.Plugins.Yae.RsEvent>): Promise<void> {
  if (event.payload.type === "achievement") {
    await loadYaeAchi(event.payload.uid, JSON.parse(event.payload.data));
    if (!yaeFlag.includes("achievement")) yaeFlag.push("achievement");
  } else if (event.payload.type === "store") {
    await loadYaeBag(event.payload.uid, JSON.parse(event.payload.data));
    if (!yaeFlag.includes("store")) yaeFlag.push("store");
  } else if (event.payload.type === "avatar") {
    await loadYaeAvatar(event.payload.uid, JSON.parse(event.payload.data));
    if (!yaeFlag.includes("avatar")) yaeFlag.push("avatar");
  } else if (event.payload.type === "prop") {
    await loadYaeProp(event.payload.uid, JSON.parse(event.payload.data));
    if (!yaeFlag.includes("prop")) yaeFlag.push("prop");
  }
  if (yaeFlag.length === 4) {
    yaeFlag = [];
    showSnackbar.success(`导入Yae数据完成，即将刷新页面`);
    await showLoading.end();
    await new Promise((resolve) => setTimeout(resolve, 1000));
    window.location.reload();
  }
}

/**
 * @since Beta v0.13.0
 * 导入成就
 * @param {string} uid - 存档UID
 * @param {TGApp.Plugins.Yae.AchiListRes} data - 成就数据
 * @returns {Promise<void>}
 */
async function loadYaeAchi(uid: string, data: TGApp.Plugins.Yae.AchiListRes): Promise<void> {
  console.warn("成就数据", data);
  await showLoading.start("正在导入成就数据", `UID:${maskUid(uid)},数量:${data.length}`);
  await TGLogger.Info(`[App][loadYaeAchi] 开始处理 ${uid} 的 ${data.length} 条成就数据`);
  try {
    await TSUserAchi.mergeUiaf(data, Number(uid));
    showSnackbar.success(`成功导入 ${maskUid(uid)} 的 ${data.length}条成就数据`);
    await TGLogger.Info(`[App][loadYaeAchi] 成功导入 ${uid} 的 ${data.length} 条成就数据`);
  } catch (e) {
    console.error(e);
    await TGLogger.Error(`[App][loadYaeAchi] 成就导入失败：${e}`);
  }
}

/**
 * 导入背包数据
 * @since Beta v0.13.0
 * @param {string} uid - 存档UID
 * @param {TGApp.Plugins.Yae.BagListRes} data - 背包数据
 * @returns {Promise<void>}
 */
async function loadYaeBag(uid: string, data: TGApp.Plugins.Yae.BagListRes): Promise<void> {
  const listM = data.filter((i) => i.kind === "material");
  const listW = data.filter((i) => i.kind === "weapon");
  const listR = data.filter((i) => i.kind === "reliquary");
  await TGLogger.Info(`[App][loadYaeBag] 接收到 ${uid} 的背包数据`);
  await TGLogger.Info(
    `[App][loadYaeBag] 材料：${listM.length},武器：${listW.length},圣遗物：${listR.length}`,
  );
  await showLoading.start("正在导入背包数据", `UID:${maskUid(uid)}`);
  try {
    await showLoading.update(`导入${maskUid(uid)}的${listM.length}条材料数据`);
    await loadYaeBagMaterial(uid, listM);
    await showLoading.update(`导入${maskUid(uid)}的${listW.length}条武器数据`);
    await loadYaeBagWeapon(uid, listW);
    await showLoading.update(`导入${maskUid(uid)}的${listR.length}条圣遗物数据`);
    await loadYaeBagRelic(uid, listR);
  } catch (e) {
    console.error(e);
    await TGLogger.Error(`[App][loadYaeBag] 导入背包数据失败：${e}`);
  }
}

/**
 * 导入背包材料数据
 * @param {string} uid - 存档UID
 * @param {Array<TGApp.Plugins.Yae.BagItemMaterial>} list - 材料数据列表
 * @returns {Promise<void>}
 */
async function loadYaeBagMaterial(
  uid: string,
  list: Array<TGApp.Plugins.Yae.BagItemMaterial>,
): Promise<void> {
  const result = await TSUserBagMaterial.saveYaeData(Number(uid), list);
  const changed = result.total - result.skip;
  await TGLogger.Info(
    `[App][loadYaeBagMaterial] UID:${uid}, Changed:${changed}, Skip:${result.skip}, Total:${result.total}`,
  );
  showSnackbar.success(`成功导入材料 ${changed} 条，跳过 ${result.skip} 条`);
}

/**
 * 导入背包武器数据
 * @param {string} uid - 存档UID
 * @param {Array<TGApp.Plugins.Yae.BagItemWeapon>} list - 武器数据列表
 * @returns {Promise<void>}
 */
async function loadYaeBagWeapon(
  uid: string,
  list: Array<TGApp.Plugins.Yae.BagItemWeapon>,
): Promise<void> {
  if (list.length === 0) return;
  await TSUserBagWeapon.saveYaeData(Number(uid), list);
  await TGLogger.Info(`[App][loadYaeBagWeapon] UID:${uid}，len:${list.length}`);
  showSnackbar.success(`成功导入 ${list.length} 条武器数据`);
}

/**
 * 导入背包圣遗物数据
 * @param {string} uid - 存档UID
 * @param {Array<TGApp.Plugins.Yae.BagItemRelic>} list - 圣遗物数据列表
 * @returns {Promise<void>}
 */
async function loadYaeBagRelic(
  uid: string,
  list: Array<TGApp.Plugins.Yae.BagItemRelic>,
): Promise<void> {
  if (list.length === 0) return;
  await TSUserBagRelic.saveYaeData(Number(uid), list);
  await TGLogger.Info(`[App][loadYaeBagRelic] UID:${uid}，len:${list.length}`);
  showSnackbar.success(`成功导入 ${list.length} 条圣遗物数据`);
}

/**
 * 处理属性
 * @param uid - 用户UID
 * @param data - 属性数据
 * @returns 无返回值
 */
async function loadYaeProp(uid: string, data: TGApp.Plugins.Yae.PropRes): Promise<void> {
  for (const [k, v] of Object.entries(data)) {
    await TSUserBagMaterial.saveYaeCoin(Number(uid), Number(k), v);
  }
}

/**
 * 处理角色数据
 * @since Beta v0.14.1
 * @param uid - 用户UID
 * @param data - 角色数据
 * @returns 无返回值
 */
async function loadYaeAvatar(uid: string, data: TGApp.Plugins.Yae.AvatarListRes): Promise<void> {
  console.warn("角色数据", data);
  await showLoading.start("正在导入角色数据", `UID:${maskUid(uid)},数量:${data.length}`);
  await TGLogger.Info(`[App][loadYaeAvatar] 开始处理 ${uid} 的 ${data.length} 个角色`);
  try {
    const count = await TSUserBagAvatar.saveYaeData(Number(uid), data);
    if (count === 0) {
      showSnackbar.warn("未识别到已拥有的角色，已跳过角色导入");
      await TGLogger.Warn(`[App][loadYaeAvatar] UID:${uid} 未识别到正式角色，跳过导入`);
      return;
    }
    showSnackbar.success(`成功导入 ${maskUid(uid)} 的 ${count} 个角色`);
    await TGLogger.Info(`[App][loadYaeAvatar] 成功导入 ${uid} 的 ${count} 个角色`);
  } catch (error) {
    console.error(error);
    await TGLogger.Error(`[App][loadYaeAvatar] 角色数据导入失败：${error}`);
  }
}

/**
 * 主题监听处理
 * @param {Event<string>} event - 事件
 * @returns {void}
 */
function handleThemeListen(event: Event<string>): void {
  theme.value = event.payload;
  document.documentElement.className = theme.value;
}

/**
 * 窗口适配监听处理
 * @param {Event<string>} event 事件
 * @returns {Promise<void>}
 */
async function handleResizeListen(event: Event<string>): Promise<void> {
  if (event.payload !== "false") {
    await resizeWindow();
    await getCurrentWindow().center();
  } else {
    await setWindowPos();
  }
}

// 启动后只执行一次的监听
async function listenOnInit(): Promise<void> {
  console.info("[App][listenOnInit] 监听初始化事件！");
  await event.listen<void>("initApp", async () => {
    const startUid =
      appStore.isLogin && userStore.account.gameBiz === "hk4e_cn" ? userStore.account.gameUid : "";
    await checkAppLoad();
    await migrateLegacyGameInstallation(gameDir.value);
    if (isLogin.value) await checkDeviceFp();
    try {
      await checkUserLoad();
      if (
        startUid &&
        startUid === userStore.account.gameUid &&
        localStorage.getItem("cn.autoCheckin." + startUid) === "1"
      ) {
        void checkinMainland(startUid);
      }
    } catch (error) {
      const message = error instanceof Error ? `${error.name}: ${error.message}` : `${error}`;
      await TGLogger.Error(`[App][listenOnInit] ${message}`);
    }
    await checkUpdate();
    try {
      await handleCommands(await getMatches());
    } catch (e) {
      console.error("获取启动参数异常");
      console.error(e);
    }
  });
}

/** 只为启动时选中的国服角色签到，不自动处理验证。 @since Beta v0.14.2 */
async function checkinMainland(gameUid: string): Promise<void> {
  const ac = userStore.account;
  const ck = userStore.cookie;
  const current = () =>
    appStore.isLogin &&
    userStore.account.gameUid === gameUid &&
    ac.gameBiz === "hk4e_cn" &&
    userStore.cookie === ck;
  if (!ck || !current()) return;
  try {
    const { default: luna } = await import("@req/lunaReq.js");
    const info = await luna.sign.stat(ac, ck);
    if (!current()) return;
    if (info.retcode !== 0 || typeof info.data?.is_sign !== "boolean") throw new Error();
    if (info.data.is_sign) return;
    const result = await luna.sign.oper(ac, ck);
    if (!current()) return;
    if (result.retcode !== 0 || result.data?.is_risk || result.data?.success !== 0)
      throw new Error();
    const after = await luna.sign.stat(ac, ck);
    if (after.retcode !== 0 || !after.data?.is_sign) throw new Error();
    if (current()) showSnackbar.success("当前国服角色签到成功");
  } catch {
    if (current()) showSnackbar.warn("国服签到未确认，请在米游社检查登录或完成验证");
  }
}

async function checkAppLoad(): Promise<void> {
  let checkDB: boolean;
  try {
    checkDB = await TGSqlite.check();
  } catch (error) {
    if (error instanceof Error) {
      await TGLogger.Error(`[App][checkAppLoad] ${error.name}: ${error.message}`);
    } else console.error(error);
    throw error;
  }
  if (!checkDB) {
    // @ts-expect-error import.meta
    buildTime.value = import.meta.env.VITE_BUILD_TIME;
    // @ts-expect-error import.meta
    await TGSqlite.update(import.meta.env.VITE_BUILD_TIME);
  } else await TGLogger.Info("[App][checkAppLoad] 数据库已成功加载！");
}

// 检测 deviceFp
async function checkDeviceFp(): Promise<void> {
  const appData = await TGSqlite.getAppData();
  const deviceFind = appData.find((item) => item.key === "deviceInfo");
  if (typeof deviceFind === "undefined") {
    if (deviceInfo.value.device_fp === "0000000000000") {
      deviceInfo.value = await OtherApi.fp(deviceInfo.value);
    }
    await TGSqlite.saveAppData("deviceInfo", JSON.stringify(deviceInfo.value));
    return;
  }
  if (JSON.parse(deviceFind.value) !== deviceInfo.value) {
    deviceInfo.value = JSON.parse(deviceFind.value);
  }
}

async function checkUserLoad(): Promise<void> {
  // 检测用户数据目录
  const appData = await TGSqlite.getAppData();
  const userDirGet = appData.find((item) => item.key === "userDir")?.value;
  if (typeof userDirGet === "undefined") await TGSqlite.saveAppData("userDir", userDir.value);
  else if (userDirGet !== userDir.value) userDir.value = userDirGet;
  await core.invoke("ensure_user_data_dir", { path: userDir.value });
  if (!isLogin.value) return;
  // 检测用户数据
  const uidDB = await TSUserAccount.account.getAllUid();
  if (uidDB.length === 0) {
    showSnackbar.warn("未检测到可用UID，请重新登录！");
    isLogin.value = false;
    await userStore.logout();
    return;
  }
  // 然后获取最近的UID
  if (uid.value === undefined || !uidDB.includes(uid.value)) {
    uid.value = uidDB[0];
  }
  const curAccount = await TSUserAccount.account.getAccount(uid.value);
  if (curAccount === false) {
    showSnackbar.error(`未获取到${maskUid(uid.value)}的账号数据！`);
    await TGLogger.Error(`[App][listenOnInit] 获取${uid.value}账号数据失败`);
    await new Promise<void>((resolve) => setTimeout(resolve, 1000));
  } else {
    briefInfo.value = curAccount.brief;
    cookie.value = curAccount.cookie;
  }
  const curGameAccount = await TSUserAccount.game.getCurAccount(uid.value);
  if (curGameAccount !== false) {
    account.value = curGameAccount;
    return;
  }
  showSnackbar.error(`未获取到${maskUid(uid.value)}的游戏数据！`);
  await TGLogger.Error(`[App][listenOnInit] 获取${uid.value}游戏数据失败`);
  await new Promise<void>((resolve) => setTimeout(resolve, 1000));
}

async function parseDeepLink(payload: string | Array<string>): Promise<string | false> {
  try {
    if (typeof payload === "string") return payload;
    if (payload.length < 2) return "tg-international://";
    return payload[1];
  } catch (e) {
    if (e instanceof Error) {
      await TGLogger.Error(`[App][parseDeepLink] ${e.name}: ${e.message}`);
    } else console.error(e);
    return false;
  }
}

async function handleDeepLink(payload: string): Promise<void> {
  if (payload === "" || payload === "tg-international://") return;
  if (
    payload.startsWith("tg-international://import_uigf") ||
    payload.startsWith("tg-international://import_uiaf")
  ) {
    await toUIAF(payload);
    return;
  }
  if (payload.startsWith("router?path=")) {
    const routerPath = payload.replace("router?path=", "");
    const target = router.resolve(routerPath);
    if (router.currentRoute.value.fullPath === target.fullPath) {
      showSnackbar.warn("已在当前页面！", 3000);
      return;
    }
    await router.push(routerPath);
    window.location.href = target.fullPath;
    return;
  }
}

async function toUIAF(link: string) {
  const url = new URL(link);
  const app = url.searchParams.get("app");
  if (app == null || app === "") {
    await router.push("/achievements");
  } else {
    await router.push("/achievements/?app=" + app);
  }
}

// 检测更新
async function checkUpdate(): Promise<void> {
  // @ts-expect-error import.meta
  if (import.meta.env.MODE !== "production") return;

  let runSilently = autoUpdateDatabase.value;
  try {
    if (!(await TGSqlite.checkUpdate())) return;
    void TGLogger.Info("[App][checkUpdate] 检测到版本更新！").catch(console.error);
    if (!runSilently) {
      const decision = await showDialog.checkF({
        title: "检测到版本更新",
        text: "两个选项都会更新本地数据库。自动更新可在设置中关闭。",
        confirmLabel: "仅本次更新",
        cancelLabel: "以后自动执行",
      });
      if (decision === undefined) {
        showSnackbar.info("可在设置页手动更新数据库", 3000);
        return;
      }
      if (decision === false) {
        autoUpdateDatabase.value = true;
        runSilently = true;
      }
    }
    // @ts-expect-error import.meta
    const currentBuildTime: string = import.meta.env.VITE_BUILD_TIME;
    await TGSqlite.update(currentBuildTime);
    buildTime.value = currentBuildTime;
  } catch (error) {
    showSnackbar.error("数据库更新失败，可在设置中重试", 3000);
    void TGLogger.Error(`[App][checkUpdate] ${String(error)}`).catch(console.error);
    return;
  }

  if (runSilently) return;
  showSnackbar.success("数据库已更新！", 3000);
  await openUrl("https://app.btmuli.ink/docs/TeyvatGuide/changelogs.html");
}

/**
 * 处理主窗口关闭请求
 * @since Beta v0.8.8
 * @returns {Promise<void>}
 */
async function handleWindowClose(): Promise<void> {
  try {
    // 根据用户设置决定是隐藏到托盘还是退出应用
    if (closeToTray.value) {
      await core.invoke("hide_main_window");
    } else {
      await core.invoke("quit_app");
    }
  } catch (e) {
    if (e instanceof Error) {
      await TGLogger.Error(`[App][handleWindowClose] ${e.name}: ${e.message}`);
    } else console.error(e);
  }
}

// 处理命令行参数
async function handleCommands(cmds: CliMatches): Promise<void> {
  if (cmds.subcommand === null) return;
  // 用户脚本
  if (cmds.subcommand.name === "us") {
    const usMatch = cmds.subcommand.matches;
    await router.push({
      name: "实用脚本",
      query: {
        auto: "true",
        uids: <Array<string>>usMatch.args.uids.value ?? [],
        exit: `${usMatch.args.exit.value ?? false}`,
        skip: `${usMatch.args.skip.value ?? false}`,
      },
    });
  } else if (cmds.subcommand.name === "srs") {
    needResize.value = "true";
  }
}
</script>
<style lang="scss" scoped>
.v-application {
  color: var(--app-page-content);
}

.app-main {
  position: relative;
}

.app-container {
  position: relative;
  z-index: 1;
  height: 100%;
  background: var(--app-page-bg);
  color: var(--app-page-content);
}

.app-page-content {
  position: relative;
  height: 100%;
}

.app-route-loading {
  display: flex;
  height: 100%;
  align-items: center;
  justify-content: center;
  color: var(--app-page-content);
  font-family: var(--font-text);
  font-size: 14px;
  gap: 12px;
}
</style>
