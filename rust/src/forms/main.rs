//! Eventos do form frmMain: o código é seu. Os handlers são métodos da
//! struct do form (gerada em `generated/`); a IDE só acrescenta os novos.

use aylis::prelude::*;
use crate::generated::FrmMain;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {}

impl FrmMain {
    /// [X] / Alt+F4: o host decide entre ir pra bandeja e fechar.
    pub fn close_query(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::ui::on_close_query(ui);
    }

    /// A engrenagem do cartão: as Configurações (entram na fase delas).
    pub fn settings_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::app_settings::open(ui, None);
    }

    pub fn record_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::app_main::record_click(ui);
    }

    /// A linha do buffer em memória inteira liga/desliga.
    pub fn replay_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::app_main::replay_toggle(ui);
    }

    pub fn pause_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::app_main::pause_click(ui);
    }

    /// "Capturar..." (janela ou área).
    pub fn capture_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::app_main::capture_click(ui);
    }

    pub fn replay_switch(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::app_main::replay_switch(self.swReplay.checked(ui));
    }

    pub fn replay_save_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::app_main::replay_save(ui);
    }

    pub fn display_change(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        crate::app_main::display_change(ui, sender, args);
    }

    pub fn library_resize(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (&sender, &args);
        crate::app_library::resized(ui);
    }

    pub fn library_search(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (&sender, &args);
        let text = self.edLibSearch.text(ui);
        crate::app_library::search(ui, &text);
    }

    pub fn library_open_dir(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (&sender, &args);
        let _ = ui;
        crate::bridge::handle_open_record_dir();
    }

    pub fn library_new_folder(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (&sender, &args);
        crate::app_library::new_folder(ui);
    }

    pub fn library_merge(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (&sender, &args);
        crate::app_library::merge_selected(ui);
    }

    pub fn library_export(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (&sender, &args);
        crate::app_library::export_selected(ui);
    }

    pub fn library_delete(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (&sender, &args);
        crate::app_library::delete_selected(ui);
    }

    pub fn library_crumb(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (&sender, &args);
        crate::app_library::crumb(ui, args);
    }

    pub fn library_background(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (&sender, &args);
        crate::app_library::background_context(ui, sender, args);
    }

    pub fn update_close(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::app_main::hide_update_banner(ui);
    }

    pub fn update_open(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::app_main::open_update_page(ui);
    }

    pub fn library_trash_drop(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::app_library::drop_on_trash(ui);
    }

    /// O Windows trocou entre o claro e o escuro: o NoOBS vai junto, se o tema segue o sistema.
    pub fn system_theme_changed(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::bridge::on_system_theme_changed();
    }

    /// Os itens dos menus de contexto da biblioteca (`pmLib*`).
    pub fn library_menu(&mut self, ui: &mut Ui, sender: ComponentId, _args: &EventArgs) {
        crate::app_library::menu_click(ui, sender);
    }

    /// A onda do botão de gravar, a cada quadro do monitor (`args`: os segundos desde o
    /// anterior).
    pub fn main_ripple_frame(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let dt = match args {
            EventArgs::Value(PropValue::Float(dt)) => *dt,
            _ => 0.0,
        };
        crate::app_main::ripple_frame(ui, dt);
    }

    /// O anel da contagem do atraso, a cada quadro do monitor.
    pub fn main_countdown_frame(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::app_main::countdown_frame(ui);
    }

    /// A janela do sistema nasceu (o HWND existe): ícone, posição e a exibição pendente.
    pub fn main_window_created(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::ui::on_window_created(ui);
    }

    /// Arquivos do Explorer soltos na janela: um vídeo ou print da pasta de gravações abre.
    pub fn main_files_drop(&mut self, ui: &mut Ui, _sender: crate::generated::Form, value: Vec<String>) {
        crate::app_library::open_dropped(ui, &value);
    }
}

