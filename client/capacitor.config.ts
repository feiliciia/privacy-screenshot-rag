import type {CapacitorConfig} from '@capacitor/cli';

const config: CapacitorConfig = {
    appId: 'com.feiliciia.privacyrag',
    appName: 'Privacy Screenshot RAG',
    webDir: 'build',
    server: {
        cleartext: true
    }
};

export default config;
