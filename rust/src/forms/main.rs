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

    /// A sessão do Windows bloqueou ou desbloqueou (Win+L, bloqueio automático, troca de
    /// usuário): o aviso vem do sistema, sem timer.
    pub fn system_session_changed(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::bridge::on_lock_changed(ui.session_locked());
    }

    /// Os monitores mudaram (entrou, saiu, outra resolução): o aviso vem do sistema.
    pub fn system_monitors_changed(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        // Fora do Windows a lista dos monitores é a do Aylis, copiada aqui para as workers.
        #[cfg(not(windows))]
        crate::win_preview::update(ui.monitors());
        let _ = ui;
        crate::bridge::on_display_change();
    }

    /// Outra abertura do NoOBS entregou os argumentos dela e saiu (a instância única do
    /// Aylis). A janela vem pelo caminho do NoOBS (o lugar, a maximizada, a bandeja), e não pelo
    /// `Show` do Aylis: por isso a recusa. A abertura do início com o Windows não mostra nada.
    pub fn app_second_instance(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let silent = match args {
            EventArgs::List(list) => list.iter().any(|a| {
                let a = a.to_lowercase();
                a.contains("/autostart") || a.contains("/tray")
            }),
            _ => false,
        };
        crate::log!("UI: outra abertura do NoOBS ({}).", if silent { "início com o Windows: nada a mostrar" } else { "mostrando a janela" });
        if !silent {
            crate::ui::restore_from_tray();
        }
        ui.refuse("");
    }

    /// Um aparelho entrou ou saiu (USB, webcam, áudio), ou mudou o som padrão: o aviso do
    /// sistema, já juntado.
    pub fn app_devices_change(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::bridge::on_device_node_change();
    }

    /// A sessão do Windows vai acabar (desligar, reiniciar, sair da conta): o processo é
    /// encerrado logo depois. O arquivo em gravação fecha antes.
    pub fn app_session_end(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::log!("UI: a sessão do Windows está acabando.");
        crate::bridge::end_session();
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

    /// O clique ou o duplo clique no ícone da bandeja: abre a janela.
    pub fn tray_click(&mut self, _ui: &mut Ui, _sender: crate::generated::TrayIcon) {
        crate::tray::on_click();
    }

    /// Um item do menu da bandeja (o texto dele).
    pub fn tray_menu(&mut self, _ui: &mut Ui, _sender: crate::generated::TrayIcon, value: String) {
        crate::tray::on_menu(&value);
    }

    /// O clique direito na bandeja: o menu com o estado de agora.
    pub fn tray_context(&mut self, ui: &mut Ui, sender: crate::generated::TrayIcon, _value: aylis::prelude::PointerEvent) {
        crate::tray::on_context(ui, sender);
    }
}

