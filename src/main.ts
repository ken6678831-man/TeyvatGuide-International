/**
 * 应用入口
 * @since Beta v0.14.2
 */

import { createApp, defineCustomElement } from "vue";
import { createVuetify } from "vuetify";

import App from "./App.vue";
import TLink from "./components/web/t-link.vue";
import router from "./router/index.js";
import store from "./store/index.js";

import "@mdi/font/css/materialdesignicons.css";
import "vuetify/styles";
import "./assets/index.scss";

const app = createApp(App);
const vuetify = createVuetify();

customElements.define("t-link", defineCustomElement(TLink));

app.use(router).use(store).use(vuetify).mount("#app");
