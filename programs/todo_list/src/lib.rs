mod contexts;

use anchor_lang::prelude::*;
use contexts::*;

declare_id!("3fMPmiTfujwu8kyjefAmbxYeC68znXFSv7JdjRz7U9od");

#[program]
pub mod todo_list {
    use super::*;

    pub fn initialize_pad(ctx: Context<InitializePda>) -> Result<()> {
        let account = &mut ctx.accounts.todo_account;
        account.bump = ctx.bumps.todo_account;
        account.total_todos = 0;
        Ok(())
    }

    pub fn add_todo(ctx: Context<AddTodo>, description: String) -> Result<()> {
        let todo_list = &mut ctx.accounts.todo_account;
        todo_list.total_todos += 1;
        let todo = Todo {
            description,
            completed: false
        };

        todo_list.todos.push(todo);
        Ok(())
    }

    pub fn update_todo(ctx: Context<UpdateTodo>, index: u8, is_completed: bool) -> Result<()> {
        let todo_list = &mut ctx.accounts.todo_account;
        let i = index as usize;
        todo_list.todos[i].completed = is_completed;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
