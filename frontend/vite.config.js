import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath, URL } from 'node:url'
import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

const rootDir = fileURLToPath(new URL('.', import.meta.url))
const pkgJson = JSON.parse(fs.readFileSync(path.join(rootDir, 'package.json'), 'utf8'))
const zaloMeta = fs.existsSync(path.join(rootDir, 'zalo-meta.json'))
  ? JSON.parse(fs.readFileSync(path.join(rootDir, 'zalo-meta.json'), 'utf8'))
  : { testingVersion: 20, deployedAt: '' }

function zaloMiniAppBundlePlugin() {
  return {
    name: 'primera-zalo-miniapp-config',
    generateBundle(_options, bundle) {
      const baseConfigPath = path.join(rootDir, 'app-config.json')
      const baseConfig = JSON.parse(fs.readFileSync(baseConfigPath, 'utf8'))

      const listCSS = []
      const listSyncJS = []

      for (const item of Object.values(bundle)) {
        if (item.type === 'asset' && item.fileName.endsWith('.css')) {
          listCSS.push(item.fileName)
        } else if (item.type === 'chunk' && item.isEntry && item.fileName.endsWith('.module.js')) {
          listSyncJS.push(item.fileName)
        }
      }

      const finalConfig = {
        ...baseConfig,
        listCSS,
        listSyncJS,
        listAsyncJS: [],
      }

      const json = `${JSON.stringify(finalConfig, null, 2)}\n`
      fs.writeFileSync(baseConfigPath, json, 'utf8')
      this.emitFile({
        type: 'asset',
        fileName: 'app-config.json',
        source: json,
      })
    },
  }
}

export default defineConfig(({ mode }) => {
  const isZalo = mode === 'zalo'
  const buildTime = new Date().toISOString()

  return {
    base: isZalo ? '' : '/',
    plugins: isZalo ? [vue(), zaloMiniAppBundlePlugin()] : [vue()],
    define: {
      'import.meta.env.VITE_APP_VERSION': JSON.stringify(pkgJson.version || '1.0.0'),
      'import.meta.env.VITE_BUILD_TIME': JSON.stringify(buildTime),
      'import.meta.env.VITE_ZALO_TESTING_VERSION': JSON.stringify(
        String(zaloMeta.testingVersion || 20)
      ),
      'import.meta.env.VITE_ZALO_DEPLOYED_AT': JSON.stringify(zaloMeta.deployedAt || ''),
      ...(isZalo ? { 'import.meta.env.VITE_ZALO_MINIAPP_BUILD': JSON.stringify('true') } : {}),
    },
    resolve: {
      alias: {
        '@': fileURLToPath(new URL('./src', import.meta.url)),
      },
    },
    build: isZalo
      ? {
          target: 'es2015',
          outDir: 'www',
          emptyOutDir: true,
          assetsInlineLimit: 0,
          rollupOptions: {
            output: {
              inlineDynamicImports: true,
              entryFileNames: 'assets/[name].[hash].module.js',
              chunkFileNames: 'assets/[name].[hash].module.js',
              assetFileNames: 'assets/[name].[hash].[ext]',
            },
          },
        }
      : undefined,
    server: {
      host: true,
      port: 5173,
      proxy: {
        '/api': {
          target: 'http://localhost:8080',
          changeOrigin: true,
        },
      },
    },
  }
})
