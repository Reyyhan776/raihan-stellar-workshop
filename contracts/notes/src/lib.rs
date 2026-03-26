#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec};

// Struktur data untuk menyimpan catatan (Memo)
#[contracttype]
#[derive(Clone, Debug)]
pub struct Memo {
    pub id: u64,
    pub subjek: String,
    pub isi: String,
}

// Key untuk mengakses penyimpanan data di ledger
const DAFTAR_MEMO: Symbol = symbol_short!("MEMO_KEY");

#[contract]
pub struct MemoContract;

#[contractimpl]
impl MemoContract {
    /// Mengambil seluruh daftar catatan yang tersimpan
    pub fn ambil_semua(env: Env) -> Vec<Memo> {
        // Mengambil data dari instance storage, jika kosong berikan Vec baru
        env.storage()
            .instance()
            .get(&DAFTAR_MEMO)
            .unwrap_or(Vec::new(&env))
    }

    /// Membuat catatan baru dan menyimpannya ke ledger
    pub fn buat_memo(env: Env, subjek: String, isi: String) -> String {
        let mut list_memo: Vec<Memo> = env.storage()
            .instance()
            .get(&DAFTAR_MEMO)
            .unwrap_or(Vec::new(&env));

        // Membuat ID unik berdasarkan timestamp ledger saat ini
        let id_baru = env.ledger().timestamp();

        let memo_baru = Memo {
            id: id_baru,
            subjek,
            isi,
        };

        // Menambahkan ke daftar dan simpan kembali
        list_memo.push_back(memo_baru);
        env.storage().instance().set(&DAFTAR_MEMO, &list_memo);

        String::from_str(&env, "Catatan berhasil disimpan!")
    }

    /// Menghapus catatan berdasarkan ID uniknya
    pub fn hapus_memo(env: Env, id_target: u64) -> String {
        let mut list_memo: Vec<Memo> = env.storage()
            .instance()
            .get(&DAFTAR_MEMO)
            .unwrap_or(Vec::new(&env));

        let mut indeks_ketemu: Option<u32> = None;

        // Mencari posisi memo yang ingin dihapus
        for i in 0..list_memo.len() {
            if let Some(memo) = list_memo.get(i) {
                if memo.id == id_target {
                    indeks_ketemu = Some(i);
                    break;
                }
            }
        }

        // Jika ditemukan, hapus dan update storage
        if let Some(posisi) = indeks_ketemu {
            list_memo.remove(posisi);
            env.storage().instance().set(&DAFTAR_MEMO, &list_memo);
            return String::from_str(&env, "Catatan telah dihapus.");
        }

        String::from_str(&env, "Maaf, catatan tidak ditemukan.")
    }
}

mod test;
