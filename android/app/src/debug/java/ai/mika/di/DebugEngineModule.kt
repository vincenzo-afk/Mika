package ai.mika.di

import ai.mika.engine.EngineRepository
import ai.mika.engine.FakeEngineRepository
import dagger.Module
import dagger.Provides
import dagger.hilt.InstallIn
import dagger.hilt.components.SingletonComponent
import javax.inject.Singleton

@Module
@InstallIn(SingletonComponent::class)
object DebugEngineModule {
    @Provides
    @Singleton
    fun provideEngineRepository(): EngineRepository = FakeEngineRepository()
}

