import { TestBed } from '@angular/core/testing';
import { MatSnackBarModule } from '@angular/material/snack-bar';
import { provideMockStore } from '@ngrx/store/testing';
import { TranslateService } from '@ngx-translate/core';
import { MockProviders } from 'ng-mocks';
import { TauriService } from './tauri.service';

describe('TauriService', () => {
    let service: TauriService;

    beforeEach(() => {
        TestBed.configureTestingModule({
            imports: [MatSnackBarModule],
            providers: [
                MockProviders(TranslateService),
                provideMockStore(),
                TauriService,
            ],
        });

        service = TestBed.inject(TauriService);
    });

    it('should be created', () => {
        expect(service).toBeTruthy();
    });

    it('should return correct app environment', () => {
        expect(service.getAppEnvironment()).toBe('tauri');
    });

    it('should have getAppVersion method', () => {
        expect(typeof service.getAppVersion).toBe('function');
        expect(service.getAppVersion()).toBeDefined();
    });

    it('should have sendIpcEvent method', () => {
        expect(typeof service.sendIpcEvent).toBe('function');
    });

    it('should have removeAllListeners method', () => {
        expect(typeof service.removeAllListeners).toBe('function');
    });

    it('should have listenOn method', () => {
        expect(typeof service.listenOn).toBe('function');
    });
});