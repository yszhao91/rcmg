// 文档使用系统中文/拉丁字体，不附带来源声明缺失的额外字体二进制。
import DefaultTheme from 'vitepress/theme-without-fonts';
import ExampleCatalog from '../components/ExampleCatalog.vue';
import AlgorithmLabs from '../components/AlgorithmLabs.vue';
import './style.css';

export default {
  extends: DefaultTheme,
  enhanceApp({ app }) {
    app.component('ExampleCatalog', ExampleCatalog);
    app.component('AlgorithmLabs', AlgorithmLabs);
  },
};
