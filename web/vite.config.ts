import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
const backend = process.env.VITE_API_PROXY || 'http://127.0.0.1:8080'
// The backend rejects requests whose Origin and Host differ, so keep the Host the browser sent.
const proxy = { target: backend, changeOrigin: false }
export default defineConfig({plugins:[react()],build:{assetsInlineLimit:(path)=>/\.woff2?$/.test(path)?false:undefined},server:{host:'127.0.0.1',port:5173,proxy:{'/api':proxy,'/legal':proxy,'/overlay':proxy,'/health':proxy,'/ready':proxy,'/ws':{...proxy,ws:true}}}})
