import { Component, inject } from '@angular/core';
import { Dialogs } from '../core/dialogs';
import { DeleteDialog } from './delete-dialog';
import { NoteDialog } from './note-dialog';
import { QuitDialog } from './quit-dialog';
import { SettingsDialog } from './settings-dialog';
import { StopDialog } from './stop-dialog';

/** The question that is open, if there is one. */
@Component({
  selector: 'app-questions',
  imports: [DeleteDialog, NoteDialog, QuitDialog, SettingsDialog, StopDialog],
  template: `
    @if (dialogs.question(); as question) {
      @switch (question.kind) {
        @case ('settings') {
          <app-settings-dialog (closed)="dialogs.close()" />
        }
        @case ('stop') {
          <app-stop-dialog (closed)="dialogs.close()" />
        }
        @case ('note') {
          <app-note-dialog [crawl]="question.crawl" (closed)="dialogs.close()" />
        }
        @case ('delete') {
          <!-- Asking again, for ever, is another dialog. -->
          @if (question.why; as why) {
            <app-delete-dialog [crawl]="question.crawl" [why]="why" (closed)="dialogs.close()" />
          } @else {
            <app-delete-dialog [crawl]="question.crawl" (closed)="dialogs.close()" />
          }
        }
        @case ('quit') {
          <app-quit-dialog (closed)="dialogs.close()" />
        }
      }
    }
  `,
})
export class Questions {
  protected readonly dialogs = inject(Dialogs);
}
