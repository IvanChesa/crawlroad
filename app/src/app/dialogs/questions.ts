import { Component, inject } from '@angular/core';
import { Dialogs } from '../core/dialogs';
import { SettingsDialog } from './settings-dialog';
import { StopDialog } from './stop-dialog';

/** The question that is open, if there is one. */
@Component({
  selector: 'app-questions',
  imports: [SettingsDialog, StopDialog],
  template: `
    @if (dialogs.question(); as question) {
      @switch (question.kind) {
        @case ('settings') {
          <app-settings-dialog (closed)="dialogs.close()" />
        }
        @case ('stop') {
          <app-stop-dialog (closed)="dialogs.close()" />
        }
      }
    }
  `,
})
export class Questions {
  protected readonly dialogs = inject(Dialogs);
}
