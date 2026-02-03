// Stub implementation of TauriService for testing
import { Injectable } from '@angular/core';
import { DataService } from 'services';

@Injectable({
    providedIn: 'root',
})
export class TauriServiceStub extends DataService {
    constructor() {
        super();
    }

    getAppVersion(): string {
        return '0.18.0';
    }

    async sendIpcEvent(type: string, payload?: unknown): Promise<any> {
        console.log('Tauri stub sendIpcEvent:', type, payload);
        return Promise.resolve({});
    }

    removeAllListeners(type: string): void {
        console.log('Tauri stub removeAllListeners:', type);
    }

    listenOn(command: string, callback: (...args: any[]) => void): void {
        console.log('Tauri stub listenOn:', command);
    }

    getAppEnvironment(): string {
        return 'tauri';
    }
}